//! Methods of the built-in types.

use std::rc::Rc;

use num_bigint::BigInt;

use crate::builtins::{make_dict, make_set, sort, update_set, Kw};
use crate::call::{call, call_attr};
use crate::ext::{self, format_spec, Ext};
use crate::iter::{collect, generator, iter};
use crate::ops::{self, to_text};
use crate::random::Random;
use crate::regex::Mode;
use crate::set::Set;
use crate::text::{is_space, Str};
use crate::value::*;

fn missing<T>(v: &Value, name: &str) -> R<T> {
    Err(Exc::new(Kind::AttributeError, format!("'{}' object has no attribute '{name}'", v.type_name())))
}

fn need(args: &[Value], i: usize) -> R<&Value> {
    args.get(i).map_or_else(|| type_error("missing a required argument"), Ok)
}

/// `v.name(*args, **kw)`.
pub fn method(v: &Value, name: &'static str, args: &[Value], kw: Kw) -> R {
    match v {
        Value::Str(s) => str_method(v, s, name, args, kw),
        Value::Dict(d) => {
            let get = |i: usize| -> R<(i64, &Value)> {
                let k = need(args, i)?;
                Ok((hash(k)?, k))
            };
            Ok(match name {
                "get" => {
                    let (h, k) = get(0)?;
                    let found = d.borrow().get(h, k).cloned();
                    found.unwrap_or_else(|| args.get(1).cloned().unwrap_or(Value::None))
                }
                "items" => Value::list(d.borrow().iter().map(|(k, v)| Value::tuple(vec![k.clone(), v.clone()])).collect()),
                "values" => Value::list(d.borrow().iter().map(|x| x.1.clone()).collect()),
                "keys" => Value::list(d.borrow().iter().map(|x| x.0.clone()).collect()),
                "pop" => {
                    let (h, k) = get(0)?;
                    let found = d.borrow_mut().remove(h, k);
                    match (found, args.get(1)) {
                        (Some(v), _) => v,
                        (None, Some(d)) => d.clone(),
                        (None, None) => return Err(Exc::new(Kind::KeyError, repr(k))),
                    }
                }
                "popitem" => match d.borrow_mut().pop_last() {
                    Some((k, v)) => Value::tuple(vec![k, v]),
                    None => return Err(Exc::new(Kind::KeyError, "popitem(): dictionary is empty")),
                },
                "setdefault" => {
                    let (h, k) = get(0)?;
                    let found = d.borrow().get(h, k).cloned();
                    found.unwrap_or_else(|| {
                        let v = args.get(1).cloned().unwrap_or(Value::None);
                        d.borrow_mut().insert(h, k.clone(), v.clone());
                        v
                    })
                }
                "update" => {
                    let more = make_dict(args, kw)?;
                    let mut d = d.borrow_mut();
                    for (h, k, v) in more.hashed() {
                        d.insert(h, k.clone(), v.clone());
                    }
                    Value::None
                }
                "clear" => {
                    let old = d.take();
                    drop(old);
                    Value::None
                }
                "copy" => Value::dict(d.borrow().clone()),
                _ => return missing(v, name),
            })
        }
        Value::List(l) => list_method(v, l, name, args, kw),
        Value::Tuple(t) => Ok(match name {
            "index" => {
                let from = args.get(1).map_or(0, ops::to_usize);
                match t.iter().skip(from).position(|x| args.first().is_some_and(|a| eq(x, a))) {
                    Some(i) => Value::int(i + from),
                    None => return value_error("tuple.index(x): x not in tuple"),
                }
            }
            "count" => Value::int(t.iter().filter(|x| args.first().is_some_and(|a| eq(x, a))).count()),
            _ => return missing(v, name),
        }),
        Value::Set(_) | Value::Frozen(_) => set_method(v, name, args),
        Value::Pattern(p) => pattern_method(v, p, name, args, kw),
        Value::Match(m) => match_method(v, m, name, args),
        Value::Ext(e) => ext_method(v, e, name, args, kw),
        Value::Float(f) if name == "is_integer" => Ok(Value::Bool(f.is_finite() && f.fract() == 0.0)),
        v => call_attr(v, name, args, kw),
    }
}

/// The names `hasattr` finds on a built-in value, and `getattr` binds.
pub fn has_method(v: &Value, name: &str) -> Option<&'static str> {
    const STR: &[&str] = &[
        "split",
        "lower",
        "strip",
        "join",
        "replace",
        "endswith",
        "rstrip",
        "startswith",
        "format",
        "upper",
        "isdigit",
        "capitalize",
        "find",
        "isalpha",
        "isupper",
        "title",
        "index",
        "partition",
        "count",
        "rfind",
        "lstrip",
        "islower",
        "isalnum",
        "rpartition",
        "rsplit",
        "isspace",
        "translate",
        "encode",
        "splitlines",
    ];
    const DICT: &[&str] = &["get", "items", "values", "keys", "pop", "popitem", "setdefault", "update", "clear", "copy"];
    const LIST: &[&str] = &["append", "extend", "insert", "pop", "remove", "index", "count", "sort", "reverse", "clear", "copy"];
    const SET: &[&str] = &[
        "add",
        "discard",
        "remove",
        "pop",
        "clear",
        "copy",
        "update",
        "difference_update",
        "union",
        "intersection",
        "difference",
        "isdisjoint",
        "issubset",
        "issuperset",
    ];
    const PATTERN: &[&str] = &["search", "match", "fullmatch", "findall", "finditer", "split", "sub", "subn"];
    const MATCH: &[&str] = &["group", "groups", "groupdict", "start", "end", "span"];
    const EXT: &[&str] = &[
        "weekday",
        "strftime",
        "replace",
        "date",
        "total_seconds",
        "limit_denominator",
        "quantize",
        "scaleb",
        "choice",
        "sample",
        "randrange",
        "getrandbits",
        "digest",
    ];
    let names = match v {
        Value::Str(_) => STR,
        Value::Dict(_) => DICT,
        Value::List(_) => LIST,
        Value::Set(_) => SET,
        Value::Frozen(_) => &SET[8..],
        Value::Tuple(_) => &["index", "count"],
        Value::Pattern(_) => PATTERN,
        Value::Match(_) => MATCH,
        Value::Ext(_) => EXT,
        Value::Float(_) => &["is_integer"],
        _ => &[],
    };
    names.iter().find(|n| **n == name).copied()
}

fn strip_with(s: &Str, chars: Option<&Value>, left: bool, right: bool) -> R {
    let hit: Box<dyn Fn(char) -> bool> = match chars {
        None | Some(Value::None) => Box::new(is_space),
        Some(v) => {
            let set = to_text(v)?.clone();
            Box::new(move |c| set.contains(c))
        }
    };
    let mut out: &str = s;
    if left {
        out = out.trim_start_matches(&*hit);
    }
    if right {
        out = out.trim_end_matches(&*hit);
    }
    Ok(if out.len() == s.len() { Value::Str(s.clone()) } else { out.into() })
}

/// A code-point range of `s` as text, with where it starts, for `find(sub, start, end)`.
fn window(s: &Str, args: &[Value], from: usize) -> R<(Str, usize)> {
    if args.len() <= from {
        return Ok((s.clone(), 0));
    }
    let n = s.count() as i64;
    let fix = |v: Option<&Value>, default: i64| match v {
        None | Some(Value::None) => Ok(default),
        Some(v) => match v.as_int() {
            Some(i) if i < 0 => Ok((i + n).max(0)),
            Some(i) => Ok(i),
            None => type_error("slice indices must be integers or None or have an __index__ method"),
        },
    };
    let (a, b) = (fix(args.get(from), 0)?, fix(args.get(from + 1), n)?.min(n));
    if a > b {
        return Ok((Str::from("\u{0}"), 0));
    }
    Ok((s.slice(a as usize, b as usize), a as usize))
}

fn affix(s: &str, v: &Value, test: fn(&str, &str) -> bool) -> R {
    Ok(Value::Bool(match v {
        Value::Str(t) => test(s, t),
        Value::Tuple(ts) => {
            for t in ts.iter() {
                if test(s, to_text(t)?) {
                    return Ok(Value::Bool(true));
                }
            }
            false
        }
        v => return type_error(format!("arg must be str or a tuple of str, not {}", v.type_name())),
    }))
}

fn is_digit(c: char) -> bool {
    crate::text::decimal_value(c).is_some() || matches!(c, '²' | '³' | '¹' | '⁰' | '⁴'..='⁹' | '₀'..='₉' | '①'..='⑨')
}

/// Every character passes, and there is at least one.
fn all_chars(s: &str, test: impl Fn(char) -> bool) -> R {
    Ok(Value::Bool(!s.is_empty() && s.chars().all(test)))
}

/// `str.lower`, reusing the string when nothing changes.
pub fn lower(s: &Str) -> Value {
    if s.is_ascii() {
        if !s.bytes().any(|b| b.is_ascii_uppercase()) {
            return Value::Str(s.clone());
        }
        return s.to_ascii_lowercase().into();
    }
    s.to_lowercase().into()
}

/// `str.split()` on white space.
pub fn split_words(s: &Str) -> Vec<Value> {
    s.split(is_space).filter(|w| !w.is_empty()).map(Value::from).collect()
}

fn split_on(s: &Str, sep: Option<&Value>, max: i64) -> R {
    let max = if max < 0 { usize::MAX } else { max as usize };
    Ok(Value::list(match sep {
        None | Some(Value::None) => {
            if max == usize::MAX {
                split_words(s)
            } else {
                let mut out = Vec::new();
                let mut rest = s.trim_start_matches(is_space);
                while !rest.is_empty() {
                    if out.len() == max {
                        out.push(rest.trim_end_matches(is_space).into());
                        break;
                    }
                    let end = rest.find(is_space).unwrap_or(rest.len());
                    out.push(rest[..end].into());
                    rest = rest[end..].trim_start_matches(is_space);
                }
                out
            }
        }
        Some(sep) => {
            let sep = to_text(sep)?;
            if sep.is_empty() {
                return value_error("empty separator");
            }
            s.splitn(max.saturating_add(1), &**sep).map(Value::from).collect()
        }
    }))
}

fn title(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut inside = false;
    for c in s.chars() {
        if inside {
            out.extend(c.to_lowercase());
        } else {
            out.extend(c.to_uppercase());
        }
        inside = c.is_lowercase() || c.is_uppercase();
    }
    out
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => c.to_uppercase().collect::<String>() + &chars.as_str().to_lowercase(),
        None => String::new(),
    }
}

pub fn join(sep: &str, items: &Value) -> R {
    let mut out = String::new();
    for (i, item) in iter(items)?.enumerate() {
        if i > 0 {
            out.push_str(sep);
        }
        match &item {
            Value::Str(s) => out.push_str(s),
            v => return type_error(format!("sequence item {i}: expected str instance, {} found", v.type_name())),
        }
    }
    Ok(out.into())
}

fn str_method(v: &Value, s: &Str, name: &'static str, args: &[Value], kw: Kw) -> R {
    let find = |last: bool| -> R<Option<usize>> {
        let sub = to_text(need(args, 0)?)?;
        let (part, from) = window(s, args, 1)?;
        let at = if last { part.rfind(&**sub) } else { part.find(&**sub) };
        Ok(at.map(|at| part.to_index(at) + from))
    };
    Ok(match name {
        "lower" => lower(s),
        "strip" => return strip_with(s, args.first(), true, true),
        "lstrip" => return strip_with(s, args.first(), true, false),
        "rstrip" => return strip_with(s, args.first(), false, true),
        "split" => {
            let max = args.get(1).or_else(|| kw.iter().find(|k| k.0 == "maxsplit").map(|k| &k.1));
            return split_on(s, args.first(), max.and_then(Value::as_int).unwrap_or(-1));
        }
        "rsplit" => {
            let max = args.get(1).and_then(Value::as_int).unwrap_or(-1);
            match args.first() {
                Some(sep @ Value::Str(_)) => {
                    let n = if max < 0 { usize::MAX } else { max as usize };
                    let mut out: Vec<Value> = s.rsplitn(n.saturating_add(1), &**to_text(sep)?).map(Value::from).collect();
                    out.reverse();
                    Value::list(out)
                }
                _ => {
                    let max = if max < 0 { usize::MAX } else { max as usize };
                    let mut out: Vec<Value> = Vec::new();
                    let mut rest = s.trim_end_matches(is_space);
                    while !rest.is_empty() {
                        if out.len() == max {
                            out.push(rest.trim_start_matches(is_space).into());
                            break;
                        }
                        let start = rest.char_indices().rev().find(|(_, c)| is_space(*c)).map_or(0, |(i, c)| i + c.len_utf8());
                        out.push(rest[start..].into());
                        rest = rest[..start].trim_end_matches(is_space);
                    }
                    out.reverse();
                    Value::list(out)
                }
            }
        }
        "join" => return join(s, need(args, 0)?),
        "startswith" => return affix(s, need(args, 0)?, |s, t| s.starts_with(t)),
        "endswith" => return affix(s, need(args, 0)?, |s, t| s.ends_with(t)),
        "replace" => {
            let (from, to) = (to_text(need(args, 0)?)?, to_text(need(args, 1)?)?);
            match args.get(2).and_then(Value::as_int).filter(|n| *n >= 0) {
                Some(n) => s.replacen(&**from, to, n as usize).into(),
                None if !s.contains(&**from) => v.clone(),
                None => s.replace(&**from, to).into(),
            }
        }
        "format" => return format_method(s, args, kw),
        "upper" => s.to_uppercase().into(),
        "title" => title(s).into(),
        "capitalize" => capitalize(s).into(),
        "isdigit" => return all_chars(s, is_digit),
        "isalpha" => return all_chars(s, char::is_alphabetic),
        "isalnum" => return all_chars(s, |c| c.is_alphanumeric() || is_digit(c)),
        "isspace" => return all_chars(s, is_space),
        "isupper" => Value::Bool(s.chars().any(char::is_uppercase) && !s.chars().any(char::is_lowercase)),
        "islower" => Value::Bool(s.chars().any(char::is_lowercase) && !s.chars().any(char::is_uppercase)),
        "find" => Value::Int(find(false)?.map_or(-1, |i| i as i64)),
        "rfind" => Value::Int(find(true)?.map_or(-1, |i| i as i64)),
        "index" => match find(false)? {
            Some(i) => Value::int(i),
            None => return value_error("substring not found"),
        },
        "count" => {
            let sub = to_text(need(args, 0)?)?;
            let (part, _) = window(s, args, 1)?;
            Value::int(if sub.is_empty() { part.count() + 1 } else { part.matches(&**sub).count() })
        }
        "partition" | "rpartition" => {
            let sep = to_text(need(args, 0)?)?;
            let at = if name == "partition" { s.find(&**sep) } else { s.rfind(&**sep) };
            Value::tuple(match at {
                Some(i) => vec![s[..i].into(), Value::Str(sep.clone()), s[i + sep.len()..].into()],
                None if name == "partition" => vec![v.clone(), "".into(), "".into()],
                None => vec!["".into(), "".into(), v.clone()],
            })
        }
        "translate" => {
            let table = need(args, 0)?;
            let mut out = String::with_capacity(s.len());
            for c in s.chars() {
                match ops::index(table, &Value::Int(c as i64)) {
                    Ok(Value::None) => {}
                    Ok(Value::Int(n)) => out.extend(char::from_u32(n as u32)),
                    Ok(v) => push_str(&mut out, &v),
                    Err(_) => out.push(c),
                }
            }
            out.into()
        }
        "encode" => Value::Ext(Rc::new(Ext::Bytes(s.as_bytes().to_vec()))),
        "splitlines" => Value::list(s.lines().map(Value::from).collect()),
        _ => return missing(v, name),
    })
}

fn format_method(s: &str, args: &[Value], kw: Kw) -> R {
    let mut out = String::with_capacity(s.len() + 32);
    let mut chars = s.chars().peekable();
    let mut auto = 0;
    while let Some(c) = chars.next() {
        match c {
            '{' if chars.peek() == Some(&'{') => {
                chars.next();
                out.push('{');
            }
            '}' => {
                if chars.next() != Some('}') {
                    return value_error("Single '}' encountered in format string");
                }
                out.push('}');
            }
            '{' => {
                let mut field = String::new();
                loop {
                    match chars.next() {
                        Some('}') => break,
                        Some(c) => field.push(c),
                        None => return value_error("expected '}' before end of string"),
                    }
                }
                let (name, spec) = field.split_once(':').unwrap_or((&field, ""));
                let missing = || Exc::new(Kind::KeyError, format!("'{name}'"));
                let v = if name.is_empty() {
                    auto += 1;
                    args.get(auto - 1).ok_or_else(|| Exc::new(Kind::IndexError, "Replacement index out of range"))?
                } else if let Ok(i) = name.parse::<usize>() {
                    args.get(i).ok_or_else(|| Exc::new(Kind::IndexError, "Replacement index out of range"))?
                } else {
                    kw.iter().find(|k| k.0 == name).map(|k| &k.1).ok_or_else(missing)?
                };
                out.push_str(&format_spec(v, spec)?);
            }
            c => out.push(c),
        }
    }
    Ok(out.into())
}

/// `format % args`.
pub fn percent(s: &str, args: &Value) -> R {
    let items: Vec<Value> = match args {
        Value::Tuple(t) => t.as_ref().clone(),
        v => vec![v.clone()],
    };
    let mut items = items.iter();
    let mut out = String::with_capacity(s.len() + 32);
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        let mut named = None;
        if chars.peek() == Some(&'(') {
            chars.next();
            let key: String = chars.by_ref().take_while(|c| *c != ')').collect();
            named = Some(ops::index(args, &key.into())?);
        }
        let mut spec = String::new();
        let kind = loop {
            match chars.next() {
                Some(c) if c.is_ascii_digit() || matches!(c, '.' | '-' | '+' | ' ' | '#') => spec.push(c),
                Some(c) => break c,
                None => return value_error("incomplete format"),
            }
        };
        if kind == '%' {
            out.push('%');
            continue;
        }
        let v = match &named {
            Some(v) => v,
            None => items.next().map_or_else(|| type_error("not enough arguments for format string"), Ok)?,
        };
        match kind {
            's' if spec.is_empty() => push_str(&mut out, v),
            's' => out.push_str(&format_spec(&Value::Str(to_str(v)), &spec)?),
            'r' => repr_to(v, &mut out),
            'd' | 'i' => {
                let n = match v {
                    Value::Float(f) => ops::float_to_int(*f)?,
                    Value::Int(_) | Value::Big(_) | Value::Bool(_) => v.clone(),
                    v => return type_error(format!("%d format: a number is required, not {}", v.type_name())),
                };
                out.push_str(&format_spec(&n, &(spec + "d"))?);
            }
            'f' | 'g' => {
                let f = match v {
                    Value::Ext(_) => ext::to_fraction(v).map(|(n, d)| n as f64 / d as f64)?,
                    v => match v.as_float() {
                        Some(f) => f,
                        None => return type_error(format!("must be real number, not {}", v.type_name())),
                    },
                };
                spec.push(kind);
                out.push_str(&format_spec(&Value::Float(f), &spec)?);
            }
            c => return value_error(format!("unsupported format character '{c}'")),
        }
    }
    if items.next().is_some() && !matches!(args, Value::Dict(_)) {
        return type_error("not all arguments converted during string formatting");
    }
    Ok(out.into())
}

fn list_method(v: &Value, l: &Rc<std::cell::RefCell<Vec<Value>>>, name: &'static str, args: &[Value], kw: Kw) -> R {
    let place = |i: i64, len: usize| if i < 0 { (i + len as i64).max(0) as usize } else { (i as usize).min(len) };
    Ok(match name {
        "append" => {
            l.borrow_mut().push(need(args, 0)?.clone());
            Value::None
        }
        "extend" => {
            let more = collect(need(args, 0)?)?;
            l.borrow_mut().extend(more);
            Value::None
        }
        "insert" => {
            let mut l = l.borrow_mut();
            let at = place(need(args, 0)?.as_int().unwrap_or(0), l.len());
            l.insert(at, need(args, 1)?.clone());
            Value::None
        }
        "pop" => {
            let mut l = l.borrow_mut();
            let i = args.first().map_or(Some(-1), Value::as_int).unwrap_or(-1);
            let at = if i < 0 { i + l.len() as i64 } else { i };
            if at < 0 || at >= l.len() as i64 {
                return Err(Exc::new(Kind::IndexError, "pop index out of range"));
            }
            l.remove(at as usize)
        }
        "remove" | "index" | "count" => {
            let x = need(args, 0)?;
            let from = args.get(1).map_or(0, ops::to_usize);
            let at = l.borrow().iter().skip(from).position(|y| eq(y, x)).map(|i| i + from);
            match (name, at) {
                ("count", _) => Value::int(l.borrow().iter().filter(|y| eq(y, x)).count()),
                ("index", Some(i)) => Value::int(i),
                (_, Some(i)) => {
                    let old = l.borrow_mut().remove(i);
                    drop(old);
                    Value::None
                }
                _ => return value_error(format!("{} is not in list", repr(x))),
            }
        }
        "sort" => {
            let mut items = l.take();
            let key = kw.iter().find(|k| k.0 == "key").map(|k| &k.1);
            let reverse = kw.iter().any(|k| k.0 == "reverse" && truthy(&k.1));
            let r = sort(&mut items, key, reverse);
            *l.borrow_mut() = items;
            r?;
            Value::None
        }
        "reverse" => {
            l.borrow_mut().reverse();
            Value::None
        }
        "clear" => {
            let old = l.take();
            drop(old);
            Value::None
        }
        "copy" => Value::list(l.borrow().clone()),
        _ => return missing(v, name),
    })
}

fn set_method(v: &Value, name: &'static str, args: &[Value]) -> R {
    let of = |v: &Value| -> R<Set> {
        match v {
            Value::Set(s) => Ok(s.borrow().clone()),
            Value::Frozen(s) => Ok(s.as_ref().clone()),
            v => make_set(v),
        }
    };
    match name {
        "union" => {
            let mut out = with_set(v, Set::copy);
            for a in args {
                update_set(&mut out, a)?;
            }
            return Ok(ops::like(v, out));
        }
        "intersection" => {
            let mut out = with_set(v, Set::copy);
            for a in args {
                out = match a {
                    Value::Set(_) | Value::Frozen(_) => with_set(a, |a| out.intersection(a)),
                    a => {
                        // Any other iterable is walked in its own order.
                        let mut next = Set::default();
                        for x in iter(a)? {
                            let h = hash(&x)?;
                            if out.contains(h, &x) {
                                next.add(h, x);
                            }
                        }
                        next
                    }
                };
            }
            return Ok(ops::like(v, out));
        }
        "difference" => {
            let mut out = with_set(v, Set::copy);
            for a in args {
                out = out.difference(&of(a)?);
            }
            return Ok(ops::like(v, out));
        }
        "isdisjoint" if matches!(need(args, 0)?, Value::Set(_) | Value::Frozen(_)) => {
            return Ok(Value::Bool(!crate::rt::meets(v, need(args, 0)?)?));
        }
        "isdisjoint" => {
            for x in iter(need(args, 0)?)? {
                if ops::contains(v, &x)? {
                    return Ok(Value::Bool(false));
                }
            }
            return Ok(Value::Bool(true));
        }
        "issubset" => return Ok(Value::Bool(with_set(v, |s| of(need(args, 0)?).map(|o| s.is_subset(&o)))?)),
        "issuperset" => return Ok(Value::Bool(with_set(v, |s| of(need(args, 0)?).map(|o| o.is_subset(s)))?)),
        "copy" => return Ok(ops::like(v, with_set(v, Set::copy))),
        _ => {}
    }
    let Value::Set(s) = v else {
        return missing(v, name);
    };
    match name {
        "add" => {
            let x = need(args, 0)?;
            s.borrow_mut().add(hash(x)?, x.clone());
        }
        "discard" | "remove" => {
            let x = need(args, 0)?;
            if !s.borrow_mut().discard(hash(x)?, x) && name == "remove" {
                return Err(Exc::new(Kind::KeyError, repr(x)));
            }
        }
        "pop" => return s.borrow_mut().pop().ok_or_else(|| Exc::new(Kind::KeyError, "pop from an empty set")),
        "clear" => {
            s.take();
        }
        "update" => {
            for a in args {
                if is(v, a) {
                    continue;
                }
                let mut out = s.take();
                let r = update_set(&mut out, a);
                *s.borrow_mut() = out;
                r?;
            }
        }
        "difference_update" => {
            for a in args {
                let gone = collect(a)?;
                let mut s = s.borrow_mut();
                for x in &gone {
                    s.discard(hash(x)?, x);
                }
                s.shake_out();
            }
        }
        _ => return missing(v, name),
    }
    Ok(Value::None)
}

fn subject(v: &Value) -> R<&Str> {
    v.as_str().map_or_else(|| type_error("expected string or bytes-like object"), Ok)
}

/// `re.search`, `re.match` or `re.fullmatch`.
pub fn re_find(p: &Value, s: &Value, flags: i64, mode: Mode) -> R {
    let p = crate::builtins::pattern(p, flags)?;
    found(&p, subject(s)?, 0, usize::MAX, mode)
}

pub fn found(p: &Rc<Pattern>, s: &Str, start: usize, end: usize, mode: Mode) -> R {
    Ok(exec(p, s, start, end, mode, false)?.map_or(Value::None, |m| Value::Match(Rc::new(m))))
}

/// No `pos` or `endpos`.
pub const WHOLE: (usize, usize) = (0, usize::MAX);

/// Every match, left to right, with an empty match allowed right after a longer one.
fn each(p: &Rc<Pattern>, s: &Str, (start, end): (usize, usize), mut f: impl FnMut(Match) -> R<bool>) -> R<()> {
    let (mut at, mut advance) = (start, false);
    while let Some(m) = exec(p, s, at, end, Mode::Search, advance)? {
        let (a, b) = (m.caps[0], m.caps[1]);
        if !f(m)? {
            break;
        }
        advance = a == b;
        at = b;
    }
    Ok(())
}

pub fn findall(p: &Rc<Pattern>, s: &Value, range: (usize, usize)) -> R {
    let mut out = Vec::new();
    let empty = |v: Value| if v.is_none() { "".into() } else { v };
    each(p, subject(s)?, range, |m| {
        out.push(match m.caps.len() / 2 - 1 {
            0 => m.group(0),
            1 => empty(m.group(1)),
            n => Value::tuple((1..=n).map(|i| empty(m.group(i))).collect()),
        });
        Ok(true)
    })?;
    Ok(Value::list(out))
}

pub fn finditer(p: &Rc<Pattern>, s: &Value, range: (usize, usize)) -> R {
    let mut out = Vec::new();
    each(p, subject(s)?, range, |m| {
        out.push(Value::Match(Rc::new(m)));
        Ok(true)
    })?;
    Ok(generator(out))
}

pub fn re_split(p: &Rc<Pattern>, s: &Value, max: i64) -> R {
    let s = subject(s)?;
    let mut out = Vec::new();
    let (mut at, mut n) = (0, 0);
    each(p, s, WHOLE, |m| {
        out.push(Value::Str(s.slice(at, m.caps[0])));
        out.extend((1..m.caps.len() / 2).map(|i| m.group(i)));
        at = m.caps[1];
        n += 1;
        Ok(max <= 0 || n < max)
    })?;
    out.push(Value::Str(s.slice(at, s.count())));
    Ok(Value::list(out))
}

enum Piece {
    Text(String),
    Group(usize),
}

fn template(p: &Pattern, t: &str) -> R<Vec<Piece>> {
    let program = p.program()?;
    let bad = |m: &str| Exc::new(Kind::ReError, m.to_string());
    let mut out = vec![];
    let mut text = String::new();
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            text.push(c);
            continue;
        }
        let group = match chars.next().ok_or_else(|| bad("bad escape (end of pattern)"))? {
            'g' => {
                if chars.next() != Some('<') {
                    return Err(bad("missing <"));
                }
                let name: String = chars.by_ref().take_while(|c| *c != '>').collect();
                match name.parse::<usize>() {
                    Ok(n) => n,
                    Err(_) => group_index(program, &name).ok_or_else(|| Exc::new(Kind::IndexError, "unknown group name"))?,
                }
            }
            c @ '1'..='9' => {
                let mut n = c as usize - 48;
                if let Some(d) = chars.peek().and_then(|d| d.to_digit(10)) {
                    n = n * 10 + d as usize;
                    chars.next();
                }
                n
            }
            'n' => {
                text.push('\n');
                continue;
            }
            't' => {
                text.push('\t');
                continue;
            }
            '\\' => {
                text.push('\\');
                continue;
            }
            c if c.is_ascii_alphabetic() => return Err(bad("bad escape")),
            c => {
                text.push('\\');
                text.push(c);
                continue;
            }
        };
        if group > program.groups {
            return Err(bad("invalid group reference"));
        }
        out.push(Piece::Text(std::mem::take(&mut text)));
        out.push(Piece::Group(group));
    }
    out.push(Piece::Text(text));
    Ok(out)
}

/// `pattern.subn(repl, s, count)`.
pub fn re_sub(p: &Rc<Pattern>, repl: &Value, s: &Value, count: i64) -> R<(Value, usize)> {
    let text = subject(s)?;
    let pieces = match repl {
        Value::Str(t) => Some(template(p, t)?),
        _ => None,
    };
    let mut out = String::new();
    let (mut at, mut n) = (0, 0);
    each(p, text, WHOLE, |m| {
        let (a, b) = (m.caps[0], m.caps[1]);
        out.push_str(&text.slice(at, a));
        at = b;
        n += 1;
        match &pieces {
            Some(pieces) => {
                for piece in pieces {
                    match piece {
                        Piece::Text(t) => out.push_str(t),
                        Piece::Group(g) => {
                            if let Some((a, b)) = m.span(*g) {
                                out.push_str(&text.slice(a, b));
                            }
                        }
                    }
                }
            }
            None => match call(repl, &[Value::Match(Rc::new(m))], &[])? {
                Value::Str(s) => out.push_str(&s),
                Value::None => {}
                v => return type_error(format!("expected str instance, {} found", v.type_name())),
            },
        }
        Ok(count <= 0 || n < count as usize)
    })?;
    if n == 0 {
        return Ok((s.clone(), 0));
    }
    out.push_str(&text.slice(at, text.count()));
    Ok((out.into(), n))
}

fn pattern_method(v: &Value, p: &Rc<Pattern>, name: &'static str, args: &[Value], kw: Kw) -> R {
    let range = (args.get(1).map_or(0, ops::to_usize), args.get(2).map_or(usize::MAX, ops::to_usize));
    let mode = match name {
        "search" => Mode::Search,
        "match" => Mode::Match,
        "fullmatch" => Mode::Full,
        "findall" => return findall(p, need(args, 0)?, range),
        "finditer" => return finditer(p, need(args, 0)?, range),
        "split" => {
            let max = args.get(1).or_else(|| kw.iter().find(|k| k.0 == "maxsplit").map(|k| &k.1));
            return re_split(p, need(args, 0)?, max.and_then(Value::as_int).unwrap_or(0));
        }
        "sub" | "subn" => {
            let count = args.get(2).or_else(|| kw.iter().find(|k| k.0 == "count").map(|k| &k.1));
            let (s, n) = re_sub(p, need(args, 0)?, need(args, 1)?, count.and_then(Value::as_int).unwrap_or(0))?;
            return Ok(if name == "sub" { s } else { Value::tuple(vec![s, Value::int(n)]) });
        }
        _ => return missing(v, name),
    };
    let s = subject(need(args, 0)?)?;
    found(p, s, range.0.min(s.count()), range.1, mode)
}

fn group_index(p: &crate::regex::Program, name: &str) -> Option<usize> {
    p.names.iter().find(|(n, _)| n == name).map(|x| x.1)
}

fn resolve(m: &Match, g: Option<&Value>) -> R<usize> {
    let index = match g {
        None => Some(0),
        Some(Value::Str(name)) => group_index(m.pattern.program()?, name),
        Some(v) => v.as_int().map(|i| i as usize).filter(|i| i * 2 < m.caps.len()),
    };
    index.ok_or_else(|| Exc::new(Kind::IndexError, "no such group"))
}

pub fn match_group(m: &Match, g: &Value) -> R {
    Ok(m.group(resolve(m, Some(g))?))
}

fn match_method(v: &Value, m: &Match, name: &'static str, args: &[Value]) -> R {
    Ok(match name {
        "group" if args.len() < 2 => m.group(resolve(m, args.first())?),
        "group" => Value::tuple(args.iter().map(|g| match_group(m, g)).collect::<R<_>>()?),
        "groups" => {
            let none = args.first().cloned().unwrap_or(Value::None);
            Value::tuple(
                (1..m.caps.len() / 2)
                    .map(|i| match m.group(i) {
                        Value::None => none.clone(),
                        v => v,
                    })
                    .collect(),
            )
        }
        "groupdict" => {
            let mut names: Vec<_> = m.pattern.program()?.names.iter().collect();
            names.sort_by_key(|x| x.1);
            let mut d = crate::set::Dict::default();
            for (name, i) in names {
                let k = Value::from(name.as_str());
                d.insert(hash(&k)?, k, m.group(*i));
            }
            Value::dict(d)
        }
        "start" | "end" | "span" => {
            let (a, b) = m.span(resolve(m, args.first())?).map_or((-1, -1), |(a, b)| (a as i64, b as i64));
            match name {
                "start" => Value::Int(a),
                "end" => Value::Int(b),
                _ => Value::tuple(vec![Value::Int(a), Value::Int(b)]),
            }
        }
        _ => return missing(v, name),
    })
}

pub fn choice(r: &mut Random, v: &Value) -> R {
    let n = ops::len(v)?;
    if n == 0 {
        return Err(Exc::new(Kind::IndexError, "Cannot choose from an empty sequence"));
    }
    ops::index(v, &Value::int(r.below(n)))
}

fn ext_method(v: &Value, e: &Ext, name: &'static str, args: &[Value], kw: Kw) -> R {
    use chrono::Datelike;
    let boxed = |e: Ext| Ok(Value::Ext(Rc::new(e)));
    if let Some(d) = e.date() {
        return match name {
            "weekday" => Ok(Value::Int(d.weekday().num_days_from_monday() as i64)),
            "date" => boxed(Ext::Date(d)),
            "strftime" => Ok(d.format(to_text(need(args, 0)?)?).to_string().into()),
            "replace" => {
                let part = |name: &str, old: i64| match kw.iter().find(|k| k.0 == name) {
                    Some((_, v)) => v.as_int().map_or_else(|| type_error("an integer is required"), Ok),
                    None => Ok(old),
                };
                boxed(ext::date(part("year", d.year() as i64)?, part("month", d.month() as i64)?, part("day", d.day() as i64)?)?)
            }
            _ => missing(v, name),
        };
    }
    match (e, name) {
        (Ext::Delta(s), "total_seconds") => Ok(Value::Float(*s as f64)),
        (Ext::Fraction(n, d), "limit_denominator") => {
            boxed(ext::limit_denominator(*n, *d, args.first().and_then(Value::as_int).unwrap_or(1_000_000) as i128)?)
        }
        (Ext::Decimal(c, e), "scaleb") => boxed(Ext::Decimal(*c, e + need(args, 0)?.as_int().unwrap_or(0) as i32)),
        (Ext::Decimal(c, e), "quantize") => match need(args, 0)? {
            Value::Ext(to) => match to.as_ref() {
                Ext::Decimal(_, to) => boxed(ext::quantize(*c, *e, *to)?),
                _ => type_error("quantize needs a Decimal"),
            },
            _ => type_error("quantize needs a Decimal"),
        },
        (Ext::Bytes(_), "digest") => Ok(v.clone()),
        (Ext::Random(r), _) => {
            let mut r = r.borrow_mut();
            match name {
                "choice" => choice(&mut r, need(args, 0)?),
                "randrange" => Ok(Value::int(r.below(ops::to_usize(need(args, 0)?)))),
                "getrandbits" => Ok(BigInt::from(r.getrandbits(ops::to_usize(need(args, 0)?) as u32)).into()),
                "random" => Ok(Value::Float(r.random())),
                "sample" => {
                    let pool = collect(need(args, 0)?)?;
                    let k = ops::to_usize(need(args, 1)?);
                    if k > pool.len() {
                        return value_error("Sample larger than population or is negative");
                    }
                    Ok(Value::list(r.sample(pool.len(), k).into_iter().map(|i| pool[i].clone()).collect()))
                }
                _ => missing(v, name),
            }
        }
        _ => missing(v, name),
    }
}
