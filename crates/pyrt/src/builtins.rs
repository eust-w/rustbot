//! The built-in functions and the parts of the standard library the bot calls.

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use num_bigint::BigInt;
use num_traits::Signed;

use crate::call::{call, getattr};
use crate::ext::{self, Ext};
use crate::iter::{collect, generator, iter, Iter};
use crate::methods as m;
use crate::ops::{self, float_to_int};
use crate::random::Random;
use crate::regex::Mode;
use crate::set::{Dict, Set};
use crate::text::{decimal_value, Str};
use crate::value::*;

macro_rules! builtins {
    ($($name:ident)*) => {
        /// A built-in function or type, or a function of a standard module (`re_search`).
        #[allow(non_camel_case_types)]
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub enum B { $($name),* }
    };
}

builtins! {
    str int float bool list tuple dict set frozenset object type_ NoneType
    len any all sorted reversed enumerate zip map range sum min max abs round divmod next iter id ord chr
    callable isinstance hasattr getattr_ format repr print hash
    re_compile re_search re_match re_fullmatch re_findall re_finditer re_split re_sub re_subn re_escape re_Pattern
    random_choice random_Random random_seed random_getstate random_setstate
    copy_deepcopy datetime_date datetime_today datetime_timedelta datetime_datetime datetime_now
    math_log math_log10 math_floor math_ceil math_sqrt math_sin math_cos math_asin math_radians
    calendar_monthrange unicodedata_normalize unicodedata_combining itertools_product
    fractions_Fraction decimal_Decimal hashlib_sha1 difflib_SequenceMatcher ast_parse int_from_bytes
    dict_fromkeys str_maketrans str_lower str_strip str_title str_capitalize str_upper str_isdigit str_isalpha
    Exception ValueError TypeError KeyError IndexError AttributeError ImportError ZeroDivisionError
}

pub type Kw<'a> = &'a [(&'static str, Value)];

thread_local! {
    static RANDOM: RefCell<Option<Random>> = const { RefCell::new(None) };
    static PATTERNS: RefCell<HashMap<(String, u32), Rc<Pattern>>> = RefCell::new(HashMap::new());
}

/// `random.seed(n)`.
pub fn seed(n: i64) {
    RANDOM.set(Some(Random::from_int(n)));
}

/// Draw from the generator that `seed` sets.
pub fn with_random<T>(f: impl FnOnce(&mut Random) -> T) -> T {
    RANDOM.with_borrow_mut(|r| {
        f(r.get_or_insert_with(|| {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default();
            Random::from_int((now.as_nanos() as i64) ^ ((std::process::id() as i64) << 32))
        }))
    })
}

fn boxed(e: Ext) -> Value {
    Value::Ext(Rc::new(e))
}

fn arg<'a>(args: &'a [Value], kw: Kw<'a>, i: usize, name: &str) -> Option<&'a Value> {
    args.get(i).or_else(|| kw.iter().find(|(k, _)| *k == name).map(|(_, v)| v))
}

fn need(args: &[Value], i: usize) -> R<&Value> {
    args.get(i).map_or_else(|| type_error("missing a required argument"), Ok)
}

fn int_arg(v: Option<&Value>, default: i64) -> i64 {
    v.and_then(Value::as_int).unwrap_or(default)
}

pub fn make_set(v: &Value) -> R<Set> {
    let mut out = Set::default();
    update_set(&mut out, v)?;
    Ok(out)
}

/// `set.update`, growing the table as CPython does for each kind of source.
pub fn update_set(out: &mut Set, v: &Value) -> R<()> {
    match v {
        Value::Set(_) | Value::Frozen(_) => with_set(v, |s| out.merge(s)),
        Value::Dict(d) => {
            let d = d.borrow();
            out.reserve(d.len());
            for (h, k, _) in d.hashed() {
                out.add(h, k.clone());
            }
        }
        v => {
            for item in iter(v)? {
                out.add(hash(&item)?, item);
            }
        }
    }
    Ok(())
}

pub fn make_dict(args: &[Value], kw: Kw) -> R<Dict> {
    let mut out = match args.first() {
        Some(Value::Dict(d)) => d.borrow().clone(),
        Some(v) => {
            let mut out = Dict::default();
            for pair in iter(v)? {
                let pair = ops::unpack(&pair, 2)?;
                out.insert(hash(&pair[0])?, pair[0].clone(), pair[1].clone());
            }
            out
        }
        None => Dict::default(),
    };
    for (k, v) in kw {
        let k = Value::from(*k);
        out.insert(hash(&k)?, k, v.clone());
    }
    Ok(out)
}

/// Sort in place with Python's stability, `key` and `reverse`.
pub fn sort(items: &mut Vec<Value>, key: Option<&Value>, reverse: bool) -> R<()> {
    let mut keyed: Vec<(Value, Value)> = Vec::with_capacity(items.len());
    for item in items.drain(..) {
        let k = match key {
            Some(f) if !f.is_none() => call(f, std::slice::from_ref(&item), &[])?,
            _ => item.clone(),
        };
        keyed.push((k, item));
    }
    if reverse {
        keyed.reverse();
    }
    let mut failed = None;
    keyed.sort_by(|a, b| match ops::compare(&a.0, &b.0) {
        Ok(o) => o.unwrap_or(std::cmp::Ordering::Equal),
        Err(e) => {
            failed.get_or_insert(e);
            std::cmp::Ordering::Equal
        }
    });
    if let Some(e) = failed {
        return Err(e);
    }
    if reverse {
        keyed.reverse();
    }
    items.extend(keyed.into_iter().map(|x| x.1));
    Ok(())
}

fn extreme(args: &[Value], kw: Kw, max: bool) -> R {
    let items = if args.len() == 1 { iter(&args[0])? } else { Iter::Owned(args.to_vec().into_iter()) };
    let key = kw.iter().find(|k| k.0 == "key").map(|k| &k.1);
    let mut best: Option<(Value, Value)> = None;
    for item in items {
        let k = match key {
            Some(f) => call(f, std::slice::from_ref(&item), &[])?,
            None => item.clone(),
        };
        let better = match &best {
            None => true,
            Some((b, _)) => {
                if max {
                    ops::gt(&k, b)?
                } else {
                    ops::lt(&k, b)?
                }
            }
        };
        if better {
            best = Some((k, item));
        }
    }
    match (best, kw.iter().find(|k| k.0 == "default")) {
        (Some((_, item)), _) => Ok(item),
        (None, Some((_, d))) => Ok(d.clone()),
        (None, None) => value_error("arg is an empty sequence"),
    }
}

fn parse_int(s: &str) -> Option<Value> {
    let s = s.trim_matches(crate::text::is_space);
    let (neg, body) = match s.as_bytes().first()? {
        b'-' => (true, &s[1..]),
        b'+' => (false, &s[1..]),
        _ => (false, s),
    };
    if body.is_empty() || body.starts_with('_') || body.ends_with('_') || body.contains("__") {
        return None;
    }
    let mut digits = String::with_capacity(body.len());
    for c in body.chars().filter(|c| *c != '_') {
        digits.push(char::from_digit(decimal_value(c)?, 10)?);
    }
    let n: BigInt = digits.parse().ok()?;
    Some(Value::from(if neg { -n } else { n }))
}

fn parse_float(s: &str) -> Option<f64> {
    let s = s.trim_matches(crate::text::is_space);
    let low = s.trim_start_matches(['+', '-']).to_ascii_lowercase();
    if matches!(low.as_str(), "inf" | "infinity" | "nan") {
        return s.parse().ok();
    }
    if !low.starts_with(|c: char| c.is_numeric() || c == '.') {
        return None;
    }
    let plain: Option<String> = s
        .chars()
        .filter(|c| *c != '_')
        .map(|c| if c.is_ascii() { Some(c) } else { decimal_value(c).and_then(|d| char::from_digit(d, 10)) })
        .collect();
    plain?.parse().ok()
}

pub fn round(v: &Value, digits: Option<i64>) -> R {
    match (v, digits) {
        (Value::Float(f), None) => float_to_int(f.round_ties_even()),
        (Value::Float(f), Some(n)) => {
            if !f.is_finite() || n > 300 {
                return Ok(v.clone());
            }
            if n >= 0 {
                return Ok(Value::Float(format!("{f:.*}", n as usize).parse().unwrap_or(*f)));
            }
            let scale = 10f64.powi(-n as i32);
            Ok(Value::Float((f / scale).round_ties_even() * scale))
        }
        (Value::Ext(e), None) => match e.as_ref() {
            Ext::Fraction(n, d) => {
                let (q, r) = (n.div_euclid(*d), n.rem_euclid(*d));
                let up = r * 2 > *d || (r * 2 == *d && q % 2 != 0);
                Ok(BigInt::from(q + up as i128).into())
            }
            _ => type_error("type doesn't define __round__ method"),
        },
        (v, digits) => match (v.as_int(), digits) {
            (Some(n), None) => Ok(Value::Int(n)),
            (Some(n), Some(d)) if d >= 0 => Ok(Value::Int(n)),
            (Some(n), Some(d)) => {
                let scale = 10i64.checked_pow(-d as u32).unwrap_or(i64::MAX);
                let (q, r) = (n.div_euclid(scale), n.rem_euclid(scale));
                let up = r * 2 > scale || (r * 2 == scale && q % 2 != 0);
                Ok(Value::Int((q + up as i64) * scale))
            }
            (None, _) if matches!(v, Value::Big(_)) => Ok(v.clone()),
            _ => type_error(format!("type {} doesn't define __round__ method", v.type_name())),
        },
    }
}

/// `isinstance(v, t)` for one built-in type.
pub fn is_a(v: &Value, t: B) -> bool {
    match t {
        B::str => matches!(v, Value::Str(_)),
        B::int => matches!(v, Value::Int(_) | Value::Bool(_) | Value::Big(_)),
        B::float => matches!(v, Value::Float(_)),
        B::bool => matches!(v, Value::Bool(_)),
        B::list => matches!(v, Value::List(_)),
        B::tuple => matches!(v, Value::Tuple(_)),
        B::dict => matches!(v, Value::Dict(_)),
        B::set => matches!(v, Value::Set(_)),
        B::frozenset => matches!(v, Value::Frozen(_)),
        B::object => true,
        B::re_Pattern => matches!(v, Value::Pattern(_)),
        B::datetime_date => matches!(v, Value::Ext(e) if e.date().is_some()),
        B::datetime_datetime => matches!(v, Value::Ext(e) if matches!(e.as_ref(), Ext::DateTime(_))),
        B::fractions_Fraction => matches!(v, Value::Ext(e) if matches!(e.as_ref(), Ext::Fraction(..))),
        B::NoneType => v.is_none(),
        _ => false,
    }
}

pub fn isinstance(v: &Value, t: &Value) -> R<bool> {
    match t {
        Value::Builtin(b) => Ok(is_a(v, *b)),
        Value::Class(c) => Ok(matches!(v, Value::Obj(o) if std::ptr::eq(o.class, *c))),
        Value::Tuple(ts) => {
            for t in ts.iter() {
                if isinstance(v, t)? {
                    return Ok(true);
                }
            }
            Ok(false)
        }
        _ => type_error("isinstance() arg 2 must be a type, a tuple of types, or a union"),
    }
}

pub fn callable(v: &Value) -> bool {
    matches!(v, Value::Func(_) | Value::Bound(_) | Value::Class(_) | Value::Builtin(_))
}

/// A pattern from a pattern or its source, compiled once per process.
pub fn pattern(v: &Value, flags: i64) -> R<Rc<Pattern>> {
    match v {
        Value::Pattern(p) => Ok(p.clone()),
        Value::Str(s) => {
            let key = (s.to_string(), flags as u32);
            if let Some(p) = PATTERNS.with_borrow(|c| c.get(&key).cloned()) {
                return Ok(p);
            }
            let p = Rc::new(Pattern { source: s.clone(), flags: flags as u32, program: Default::default() });
            p.program()?;
            PATTERNS.with_borrow_mut(|c| c.insert(key, p.clone()));
            Ok(p)
        }
        v => type_error(format!("first argument must be string or compiled pattern, not {}", v.type_name())),
    }
}

/// `re.compile` at module level: the pattern is known to be valid, so it is parsed on first use.
pub fn lazy_pattern(v: &Value, flags: i64) -> R {
    match v {
        Value::Str(s) => {
            Ok(Value::Pattern(Rc::new(Pattern { source: s.clone(), flags: flags as u32, program: Default::default() })))
        }
        v => pattern(v, flags).map(Value::Pattern),
    }
}

pub fn escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        if "()[]{}?*+-|^$\\.&~# \t\n\r\u{b}\u{c}".contains(c) {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

pub fn deepcopy(v: &Value, memo: &mut HashMap<usize, Value>) -> R {
    let at = match v {
        Value::List(_) | Value::Dict(_) | Value::Set(_) | Value::Obj(_) => v.addr().unwrap_or(0),
        Value::Tuple(items) => {
            let copied: Vec<Value> = items.iter().map(|x| deepcopy(x, memo)).collect::<R<_>>()?;
            // A tuple of things that copy to themselves is itself.
            let same = copied.iter().zip(items.iter()).all(|(a, b)| is(a, b) || matches!((a, b), (Value::Float(_), _)));
            return Ok(if same { v.clone() } else { Value::tuple(copied) });
        }
        Value::Ext(e) => {
            return Ok(match e.as_ref() {
                Ext::Random(r) => boxed(Ext::Random(RefCell::new(r.borrow().clone()))),
                _ => v.clone(),
            })
        }
        Value::Iter(_) | Value::Match(_) | Value::Module(_) if !matches!(v, Value::Match(_)) => {
            return type_error(format!("cannot pickle '{}' object", v.type_name()))
        }
        v => return Ok(v.clone()),
    };
    if let Some(done) = memo.get(&at) {
        return Ok(done.clone());
    }
    match v {
        Value::List(l) => {
            let out = Rc::new(RefCell::new(Vec::with_capacity(l.borrow().len())));
            memo.insert(at, Value::List(out.clone()));
            for item in l.borrow().iter() {
                let item = deepcopy(item, memo)?;
                out.borrow_mut().push(item);
            }
            Ok(Value::List(out))
        }
        Value::Dict(d) => {
            let out = Rc::new(RefCell::new(Dict::default()));
            memo.insert(at, Value::Dict(out.clone()));
            for (h, k, x) in d.borrow().hashed() {
                let (k, x) = (deepcopy(k, memo)?, deepcopy(x, memo)?);
                out.borrow_mut().insert(h, k, x);
            }
            Ok(Value::Dict(out))
        }
        Value::Set(s) => {
            let mut out = Set::default();
            for (h, k) in s.borrow().entries() {
                out.add(h, k.clone());
            }
            let out = Value::set(out);
            memo.insert(at, out.clone());
            Ok(out)
        }
        Value::Obj(o) => {
            let mut fields = Vec::new();
            for (k, x) in o.fields.borrow().iter() {
                fields.push((*k, deepcopy(x, memo)?));
            }
            Ok(Value::Obj(Rc::new(Obj { class: o.class, fields: RefCell::new(fields) })))
        }
        v => Ok(v.clone()),
    }
}

fn product(args: &[Value]) -> R {
    let pools: Vec<Vec<Value>> = args.iter().map(collect).collect::<R<_>>()?;
    let mut rows: Vec<Vec<Value>> = vec![Vec::new()];
    for pool in &pools {
        rows = rows.iter().flat_map(|row| pool.iter().map(move |x| row.iter().cloned().chain([x.clone()]).collect())).collect();
    }
    Ok(generator(rows.into_iter().map(Value::tuple).collect()))
}

/// `difflib.SequenceMatcher(None, a, b).ratio()`.
pub fn similarity(a: &str, b: &str) -> f64 {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut places: HashMap<char, Vec<usize>> = HashMap::new();
    for (i, c) in b.iter().enumerate() {
        places.entry(*c).or_default().push(i);
    }
    if b.len() >= 200 {
        let limit = b.len() / 100 + 1;
        places.retain(|_, at| at.len() <= limit);
    }
    let mut matched = 0;
    let mut todo = vec![(0, a.len(), 0, b.len())];
    while let Some((alo, ahi, blo, bhi)) = todo.pop() {
        let (mut i0, mut j0, mut size) = (alo, blo, 0);
        let mut runs: HashMap<usize, usize> = HashMap::new();
        for (i, c) in a.iter().enumerate().take(ahi).skip(alo) {
            let mut next = HashMap::new();
            for &j in places.get(c).map_or(&[][..], |x| x) {
                if j < blo {
                    continue;
                }
                if j >= bhi {
                    break;
                }
                let k = if j > 0 { runs.get(&(j - 1)).copied().unwrap_or(0) } else { 0 } + 1;
                next.insert(j, k);
                if k > size {
                    (i0, j0, size) = (i + 1 - k, j + 1 - k, k);
                }
            }
            runs = next;
        }
        while i0 > alo && j0 > blo && a[i0 - 1] == b[j0 - 1] {
            (i0, j0, size) = (i0 - 1, j0 - 1, size + 1);
        }
        while i0 + size < ahi && j0 + size < bhi && a[i0 + size] == b[j0 + size] {
            size += 1;
        }
        if size > 0 {
            matched += size;
            todo.push((alo, i0, blo, j0));
            todo.push((i0 + size, ahi, j0 + size, bhi));
        }
    }
    let total = a.len() + b.len();
    if total == 0 {
        1.0
    } else {
        2.0 * matched as f64 / total as f64
    }
}

fn sha1(data: &[u8]) -> Vec<u8> {
    let mut h = [0x67452301u32, 0xefcdab89, 0x98badcfe, 0x10325476, 0xc3d2e1f0];
    let mut bytes = data.to_vec();
    bytes.push(0x80);
    while bytes.len() % 64 != 56 {
        bytes.push(0);
    }
    bytes.extend_from_slice(&(data.len() as u64 * 8).to_be_bytes());
    for chunk in bytes.chunks_exact(64) {
        let mut w = [0u32; 80];
        for (i, b) in chunk.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([b[0], b[1], b[2], b[3]]);
        }
        for i in 16..80 {
            w[i] = (w[i - 3] ^ w[i - 8] ^ w[i - 14] ^ w[i - 16]).rotate_left(1);
        }
        let [mut a, mut b, mut c, mut d, mut e] = h;
        for (i, w) in w.iter().enumerate() {
            let (f, k) = match i / 20 {
                0 => ((b & c) | (!b & d), 0x5a827999),
                1 => (b ^ c ^ d, 0x6ed9eba1),
                2 => ((b & c) | (b & d) | (c & d), 0x8f1bbcdc),
                _ => (b ^ c ^ d, 0xca62c1d6u32),
            };
            let t = a.rotate_left(5).wrapping_add(f).wrapping_add(e).wrapping_add(k).wrapping_add(*w);
            (e, d, c, b, a) = (d, c, b.rotate_left(30), a, t);
        }
        for (h, x) in h.iter_mut().zip([a, b, c, d, e]) {
            *h = h.wrapping_add(x);
        }
    }
    h.iter().flat_map(|x| x.to_be_bytes()).collect()
}

fn float_of(v: &Value) -> R<f64> {
    match v {
        Value::Str(s) => {
            parse_float(s).map_or_else(|| value_error(format!("could not convert string to float: {}", repr(v))), Ok)
        }
        Value::Ext(_) => ext::to_fraction(v).map(|(n, d)| n as f64 / d as f64),
        v => v
            .as_float()
            .map_or_else(|| type_error(format!("float() argument must be a string or a number, not '{}'", v.type_name())), Ok),
    }
}

/// Call a built-in.
pub fn b(f: B, args: &[Value], kw: Kw) -> R {
    let bool = |x: bool| Ok(Value::Bool(x));
    let float = |f: fn(f64) -> f64| Ok(Value::Float(f(float_of(need(args, 0)?)?)));
    Ok(match f {
        B::str => match args.first() {
            Some(v) => Value::Str(to_str(v)),
            None => "".into(),
        },
        B::repr => repr(need(args, 0)?).into(),
        B::int => match args.first() {
            None => Value::Int(0),
            Some(Value::Str(s)) => match parse_int(s) {
                Some(n) => n,
                None => return value_error(format!("invalid literal for int() with base 10: {}", repr(&args[0]))),
            },
            Some(Value::Float(f)) => return float_to_int(*f),
            Some(Value::Bool(b)) => Value::Int(*b as i64),
            Some(v @ (Value::Int(_) | Value::Big(_))) => v.clone(),
            Some(v @ Value::Ext(e)) if matches!(e.as_ref(), Ext::Fraction(..) | Ext::Decimal(..)) => {
                let (n, d) = ext::to_fraction(v)?;
                BigInt::from(n / d).into()
            }
            Some(v) => {
                return type_error(format!(
                    "int() argument must be a string, a bytes-like object or a number, not '{}'",
                    v.type_name()
                ))
            }
        },
        B::float => match args.first() {
            None => Value::Float(0.0),
            Some(v) => Value::Float(float_of(v)?),
        },
        B::bool => return bool(args.first().is_some_and(truthy)),
        B::list => Value::list(args.first().map_or(Ok(Vec::new()), collect)?),
        B::tuple => match args.first() {
            Some(t @ Value::Tuple(_)) => t.clone(),
            Some(v) => Value::tuple(collect(v)?),
            None => Value::tuple(Vec::new()),
        },
        B::dict => Value::dict(make_dict(args, kw)?),
        B::set => Value::set(args.first().map_or(Ok(Set::default()), make_set)?),
        B::frozenset => match args.first() {
            Some(v @ Value::Frozen(_)) => v.clone(),
            Some(v) => Value::Frozen(Rc::new(make_set(v)?)),
            None => Value::Frozen(Rc::default()),
        },
        B::object => {
            static OBJECT: Class = Class { name: "object", methods: &[] };
            Value::Obj(Rc::new(Obj { class: &OBJECT, fields: RefCell::default() }))
        }
        B::type_ => match need(args, 0)? {
            Value::Obj(o) => Value::Class(o.class),
            v => {
                let types = [B::bool, B::str, B::int, B::float, B::list, B::tuple, B::dict, B::set, B::frozenset, B::NoneType];
                Value::Builtin(types.into_iter().find(|t| is_a(v, *t)).unwrap_or(B::object))
            }
        },
        B::len => Value::int(ops::len(need(args, 0)?)?),
        B::any => return bool(iter(need(args, 0)?)?.any(|x| truthy(&x))),
        B::all => return bool(iter(need(args, 0)?)?.all(|x| truthy(&x))),
        B::sorted => {
            let mut items = collect(need(args, 0)?)?;
            let reverse = arg(&[], kw, 0, "reverse").is_some_and(truthy);
            sort(&mut items, arg(&[], kw, 0, "key"), reverse)?;
            Value::list(items)
        }
        B::reversed => {
            let v = need(args, 0)?;
            if matches!(v, Value::Set(_) | Value::Frozen(_) | Value::Iter(_)) {
                return type_error(format!("'{}' object is not reversible", v.type_name()));
            }
            let mut items = collect(v)?;
            items.reverse();
            generator(items)
        }
        B::enumerate => {
            let start = int_arg(arg(args, kw, 1, "start"), 0);
            let pairs = iter(need(args, 0)?)?.zip(start..).map(|(v, i)| Value::tuple(vec![Value::Int(i), v]));
            generator(pairs.collect())
        }
        B::zip => {
            let mut its: Vec<Iter> = args.iter().map(iter).collect::<R<_>>()?;
            let mut out = Vec::new();
            'rows: while !its.is_empty() {
                let mut row = Vec::with_capacity(its.len());
                for it in &mut its {
                    match it.next() {
                        Some(v) => row.push(v),
                        None => break 'rows,
                    }
                }
                out.push(Value::tuple(row));
            }
            generator(out)
        }
        B::map => {
            let mut out = Vec::new();
            for v in iter(need(args, 1)?)? {
                out.push(call(&args[0], &[v], &[])?);
            }
            generator(out)
        }
        B::range => {
            let n = |i: usize| match args.get(i) {
                Some(v) => v
                    .as_int()
                    .map_or_else(|| type_error(format!("'{}' object cannot be interpreted as an integer", v.type_name())), Ok),
                None => Ok(1),
            };
            let r = if args.len() == 1 { (0, n(0)?, 1) } else { (n(0)?, n(1)?, n(2)?) };
            if r.2 == 0 {
                return value_error("range() arg 3 must not be zero");
            }
            Value::Range(Rc::new(r))
        }
        B::sum => {
            let mut total = args.get(1).cloned().unwrap_or(Value::Int(0));
            for v in iter(need(args, 0)?)? {
                total = ops::add(&total, &v)?;
            }
            total
        }
        B::min => return extreme(args, kw, false),
        B::max => return extreme(args, kw, true),
        B::abs => match need(args, 0)? {
            Value::Float(f) => Value::Float(f.abs()),
            Value::Big(n) => n.abs().into(),
            v if ops::lt(
                v,
                &if matches!(v, Value::Ext(_)) && v.type_name() == "datetime.timedelta" {
                    boxed(Ext::Delta(0))
                } else {
                    Value::Int(0)
                },
            )? =>
            {
                ops::neg(v)?
            }
            v => v.clone(),
        },
        B::round => return round(need(args, 0)?, arg(args, kw, 1, "ndigits").and_then(Value::as_int)),
        B::divmod => {
            let (q, r) = ops::floor_div_mod(need(args, 0)?, need(args, 1)?)?;
            Value::tuple(vec![q, r])
        }
        B::next => {
            let it = need(args, 0)?;
            if !matches!(it, Value::Iter(_)) {
                return type_error(format!("'{}' object is not an iterator", it.type_name()));
            }
            match (iter(it)?.next(), args.get(1)) {
                (Some(v), _) => v,
                (None, Some(d)) => d.clone(),
                (None, None) => return Err(Exc::new(Kind::StopIteration, "")),
            }
        }
        B::iter => match need(args, 0)? {
            v @ Value::Iter(_) => v.clone(),
            v => Value::Iter(Rc::new(RefCell::new(iter(v)?))),
        },
        B::id => Value::Int(match need(args, 0)? {
            v @ (Value::None | Value::Int(_) | Value::Bool(_)) => hash(v)?,
            v => v.addr().unwrap_or(0) as i64,
        }),
        B::ord => match need(args, 0)?.as_str() {
            Some(s) if s.count() == 1 => Value::Int(s.char_at(0) as i64),
            _ => return type_error("ord() expected a character"),
        },
        B::chr => match char::from_u32(int_arg(args.first(), -1) as u32) {
            Some(c) => c.to_string().into(),
            None => return value_error("chr() arg not in range(0x110000)"),
        },
        B::callable => return bool(callable(need(args, 0)?)),
        B::isinstance => return bool(isinstance(need(args, 0)?, need(args, 1)?)?),
        B::hasattr => return bool(getattr(need(args, 0)?, ops::to_text(need(args, 1)?)?).is_ok()),
        B::getattr_ => match (getattr(need(args, 0)?, ops::to_text(need(args, 1)?)?), args.get(2)) {
            (Err(e), Some(d)) if e.is(&[Kind::AttributeError]) => d.clone(),
            (r, _) => return r,
        },
        B::format => {
            let spec = args.get(1).and_then(Value::as_str).cloned().unwrap_or_else(|| Str::from(""));
            ext::format_spec(need(args, 0)?, &spec)?.into()
        }
        B::print => {
            let line: Vec<String> = args.iter().map(|v| to_str(v).to_string()).collect();
            println!("{}", line.join(" "));
            Value::None
        }
        B::hash => Value::Int(hash(need(args, 0)?)?),
        B::re_compile => Value::Pattern(pattern(need(args, 0)?, int_arg(arg(args, kw, 1, "flags"), 0))?),
        B::re_search => return m::re_find(&args[0], need(args, 1)?, int_arg(arg(args, kw, 2, "flags"), 0), Mode::Search),
        B::re_match => return m::re_find(&args[0], need(args, 1)?, int_arg(arg(args, kw, 2, "flags"), 0), Mode::Match),
        B::re_fullmatch => return m::re_find(&args[0], need(args, 1)?, int_arg(arg(args, kw, 2, "flags"), 0), Mode::Full),
        B::re_findall => return m::findall(&pattern(&args[0], int_arg(arg(args, kw, 2, "flags"), 0))?, need(args, 1)?, m::WHOLE),
        B::re_finditer => {
            return m::finditer(&pattern(&args[0], int_arg(arg(args, kw, 2, "flags"), 0))?, need(args, 1)?, m::WHOLE)
        }
        B::re_split => {
            let p = pattern(&args[0], int_arg(arg(args, kw, 3, "flags"), 0))?;
            return m::re_split(&p, need(args, 1)?, int_arg(arg(args, kw, 2, "maxsplit"), 0));
        }
        B::re_sub | B::re_subn => {
            let p = pattern(&args[0], int_arg(arg(args, kw, 4, "flags"), 0))?;
            let (s, n) = m::re_sub(&p, need(args, 1)?, need(args, 2)?, int_arg(arg(args, kw, 3, "count"), 0))?;
            if f == B::re_sub {
                s
            } else {
                Value::tuple(vec![s, Value::int(n)])
            }
        }
        B::re_escape => escape(ops::to_text(need(args, 0)?)?).into(),
        B::random_choice => return with_random(|r| m::choice(r, need(args, 0)?)),
        B::random_Random => match args.first() {
            None | Some(Value::None) => boxed(Ext::Random(RefCell::new(with_random(|r| r.clone())))),
            Some(v) => match v.as_int() {
                Some(n) => boxed(Ext::Random(RefCell::new(Random::from_int(n)))),
                None => boxed(Ext::Random(RefCell::new(big_seed(v)?))),
            },
        },
        B::random_seed => {
            seed(int_arg(args.first(), 0));
            Value::None
        }
        B::random_getstate => boxed(Ext::State(with_random(|r| r.clone()))),
        B::random_setstate => {
            if let Value::Ext(e) = need(args, 0)? {
                if let Ext::State(r) = e.as_ref() {
                    RANDOM.set(Some(r.clone()));
                }
            }
            Value::None
        }
        B::copy_deepcopy => return deepcopy(need(args, 0)?, &mut HashMap::new()),
        B::datetime_date => {
            let part = |i, name| match arg(args, kw, i, name) {
                Some(v) => v.as_int().map_or_else(|| type_error("an integer is required"), Ok),
                None => type_error("missing a required argument"),
            };
            boxed(ext::date(part(0, "year")?, part(1, "month")?, part(2, "day")?)?)
        }
        B::datetime_datetime => {
            let part = |i: usize| args.get(i).and_then(Value::as_int).unwrap_or(0);
            let time = (part(3) as u32, part(4) as u32, part(5) as u32);
            match ext::date(part(0), part(1), part(2))?.date().and_then(|d| d.and_hms_opt(time.0, time.1, time.2)) {
                Some(d) => boxed(Ext::DateTime(d)),
                None => return value_error("hour must be in 0..23"),
            }
        }
        B::datetime_today => boxed(Ext::Date(chrono::Local::now().date_naive())),
        B::datetime_now if args.is_empty() => boxed(Ext::DateTime(chrono::Local::now().naive_local())),
        B::datetime_now => boxed(Ext::DateTime(chrono::Utc::now().naive_utc())),
        B::datetime_timedelta => {
            let units = [("days", 86400.0), ("seconds", 1.0), ("minutes", 60.0), ("hours", 3600.0), ("weeks", 604800.0)];
            let mut total = 0.0;
            for (name, v) in args.iter().zip(["days", "seconds"]).map(|(v, n)| (n, v)).chain(kw.iter().map(|k| (k.0, &k.1))) {
                let unit = units.iter().find(|u| u.0 == name).map_or(0.0, |u| u.1);
                match v.as_float() {
                    Some(n) => total += n * unit,
                    None => return type_error("unsupported type for timedelta component"),
                }
            }
            if total.abs() > 8.64e13 {
                return Err(Exc::new(Kind::OverflowError, "days out of range"));
            }
            boxed(Ext::Delta(total.round_ties_even() as i64))
        }
        B::math_log => match float_of(need(args, 0)?)? {
            x if x <= 0.0 => return value_error("math domain error"),
            x => Value::Float(x.ln()),
        },
        B::math_log10 => match float_of(need(args, 0)?)? {
            x if x <= 0.0 => return value_error("math domain error"),
            x => Value::Float(x.log10()),
        },
        B::math_sqrt => match float_of(need(args, 0)?)? {
            x if x < 0.0 => return value_error("math domain error"),
            x => Value::Float(x.sqrt()),
        },
        B::math_floor => return float_to_int(float_of(need(args, 0)?)?.floor()),
        B::math_ceil => return float_to_int(float_of(need(args, 0)?)?.ceil()),
        B::math_sin => return float(f64::sin),
        B::math_cos => return float(f64::cos),
        B::math_asin => return float(f64::asin),
        B::math_radians => return float(|x| x * (std::f64::consts::PI / 180.0)),
        B::calendar_monthrange => {
            let (y, month) = (int_arg(args.first(), 0), int_arg(args.get(1), 0));
            let first = boxed(ext::date(y, month, 1)?);
            let next = if month == 12 { ext::date(y + 1, 1, 1)? } else { ext::date(y, month + 1, 1)? };
            let days = ops::sub(&boxed(next), &first)?;
            Value::tuple(vec![m::method(&first, "weekday", &[], &[])?, getattr(&days, "days")?])
        }
        B::unicodedata_normalize => {
            use unicode_normalization::UnicodeNormalization;
            ops::to_text(need(args, 1)?)?.nfkd().collect::<String>().into()
        }
        B::unicodedata_combining => {
            let c = ops::to_text(need(args, 0)?)?.chars().next().unwrap_or(' ');
            Value::Int(unicode_normalization::char::canonical_combining_class(c) as i64)
        }
        B::itertools_product => return product(args),
        B::fractions_Fraction => {
            let (n, d) = ext::to_fraction(need(args, 0)?)?;
            match args.get(1) {
                None => boxed(Ext::Fraction(n, d)),
                Some(v) => {
                    let (p, q) = ext::to_fraction(v)?;
                    boxed(ext::fraction(n * q, d * p)?)
                }
            }
        }
        B::decimal_Decimal => match need(args, 0)? {
            Value::Str(s) => boxed(ext::parse_decimal(s)?),
            v => boxed(Ext::Decimal(int_arg(Some(v), 0) as i128, 0)),
        },
        B::hashlib_sha1 => match need(args, 0)? {
            Value::Ext(e) => match e.as_ref() {
                Ext::Bytes(x) => boxed(Ext::Bytes(sha1(x))),
                _ => return type_error("object supporting the buffer API required"),
            },
            _ => return type_error("Strings must be encoded before hashing"),
        },
        B::int_from_bytes => match need(args, 0)? {
            Value::Ext(e) => match e.as_ref() {
                Ext::Bytes(x) => Value::from(BigInt::from_bytes_be(num_bigint::Sign::Plus, x)),
                _ => return type_error("cannot convert object to bytes"),
            },
            _ => return type_error("cannot convert object to bytes"),
        },
        B::difflib_SequenceMatcher => Value::Float(similarity(ops::to_text(need(args, 1)?)?, ops::to_text(need(args, 2)?)?)),
        B::ast_parse => boxed(Ext::Expression(ops::to_text(need(args, 0)?)?.to_string())),
        B::dict_fromkeys => {
            let mut out = Dict::default();
            let value = args.get(1).cloned().unwrap_or(Value::None);
            for k in iter(need(args, 0)?)? {
                out.insert(hash(&k)?, k, value.clone());
            }
            Value::dict(out)
        }
        B::str_maketrans => {
            let mut out = Dict::default();
            let mut put = |k: Value, v: Value| -> R<()> {
                let k = match &k {
                    Value::Str(s) if s.count() == 1 => Value::Int(s.char_at(0) as i64),
                    _ => k,
                };
                out.insert(hash(&k)?, k, v);
                Ok(())
            };
            match (args.first(), args.get(1)) {
                (Some(Value::Dict(d)), None) => {
                    for (k, v) in d.borrow().iter() {
                        put(k.clone(), v.clone())?;
                    }
                }
                (Some(a), Some(b)) => {
                    let (a, b) = (collect(a)?, collect(b)?);
                    if a.len() != b.len() {
                        return value_error("the first two maketrans arguments must have equal length");
                    }
                    for (k, v) in a.into_iter().zip(b) {
                        put(k, v)?;
                    }
                    if let Some(gone) = args.get(2) {
                        for k in iter(gone)? {
                            put(k, Value::None)?;
                        }
                    }
                }
                _ => return type_error("maketrans expects a dict"),
            }
            Value::dict(out)
        }
        B::str_lower => return m::method(need(args, 0)?, "lower", &[], &[]),
        B::str_upper => return m::method(need(args, 0)?, "upper", &[], &[]),
        B::str_strip => return m::method(need(args, 0)?, "strip", &[], &[]),
        B::str_title => return m::method(need(args, 0)?, "title", &[], &[]),
        B::str_capitalize => return m::method(need(args, 0)?, "capitalize", &[], &[]),
        B::str_isdigit => return m::method(need(args, 0)?, "isdigit", &[], &[]),
        B::str_isalpha => return m::method(need(args, 0)?, "isalpha", &[], &[]),
        f => return type_error(format!("{f:?} cannot be called")),
    })
}

fn big_seed(v: &Value) -> R<Random> {
    match v {
        Value::Big(n) => Ok(Random::from_key(&n.magnitude().to_u32_digits())),
        v => type_error(format!("a seed of type {} is not supported", v.type_name())),
    }
}
