//! Operators and subscripts.

use std::cmp::Ordering;
use std::rc::Rc;

use num_bigint::BigInt;
use num_traits::{Signed, ToPrimitive, Zero};

use crate::ext::{fraction, to_fraction, Ext};
use crate::iter::{collect, range_len};
use crate::set::Set;
use crate::text::Str;
use crate::value::*;

fn unsupported<T>(op: &str, a: &Value, b: &Value) -> R<T> {
    type_error(format!("unsupported operand type(s) for {op}: '{}' and '{}'", a.type_name(), b.type_name()))
}

fn big(v: &Value) -> Option<BigInt> {
    match v {
        Value::Big(n) => Some(n.as_ref().clone()),
        v => v.as_int().map(BigInt::from),
    }
}

fn ext(e: Ext) -> Value {
    Value::Ext(Rc::new(e))
}

fn is_fraction(v: &Value) -> bool {
    matches!(v, Value::Ext(e) if matches!(e.as_ref(), Ext::Fraction(..)))
}

/// Arithmetic where one side is a Fraction: exact unless the other side is a float.
fn with_fraction(
    a: &Value,
    b: &Value,
    float: impl Fn(f64, f64) -> f64,
    exact: impl Fn((i128, i128), (i128, i128)) -> R<Ext>,
) -> Option<R> {
    if !(is_fraction(a) || is_fraction(b)) {
        return None;
    }
    let as_f = |v: &Value| match v {
        Value::Ext(e) => match e.as_ref() {
            Ext::Fraction(n, d) => Some(*n as f64 / *d as f64),
            _ => None,
        },
        v => v.as_float(),
    };
    if matches!(a, Value::Float(_)) || matches!(b, Value::Float(_)) {
        return Some(match (as_f(a), as_f(b)) {
            (Some(a), Some(b)) => Ok(Value::Float(float(a, b))),
            _ => unsupported("arithmetic", a, b),
        });
    }
    let number = |v: &Value| if v.as_str().is_some() { type_error("unsupported operand") } else { to_fraction(v) };
    Some(number(a).and_then(|x| number(b).and_then(|y| exact(x, y))).map(ext))
}

pub fn add(a: &Value, b: &Value) -> R {
    match (a, b) {
        (Value::Str(x), Value::Str(y)) => {
            if x.is_empty() {
                return Ok(b.clone());
            }
            if y.is_empty() {
                return Ok(a.clone());
            }
            let mut s = String::with_capacity(x.len() + y.len());
            s.push_str(x);
            s.push_str(y);
            Ok(s.into())
        }
        (Value::Int(x), Value::Int(y)) => Ok(x.checked_add(*y).map_or_else(|| (BigInt::from(*x) + *y).into(), Value::Int)),
        (Value::Tuple(x), Value::Tuple(y)) => Ok(Value::tuple(x.iter().chain(y.iter()).cloned().collect())),
        (Value::List(x), Value::List(y)) => {
            let mut out = x.borrow().clone();
            out.extend(y.borrow().iter().cloned());
            Ok(Value::list(out))
        }
        _ => {
            if let Some(r) = with_fraction(a, b, |x, y| x + y, |(a, b), (c, d)| fraction(a * d + c * b, b * d)) {
                return r;
            }
            if let (Value::Ext(x), Value::Ext(y)) = (a, b) {
                return match (x.as_ref(), y.as_ref()) {
                    (Ext::Delta(p), Ext::Delta(q)) => Ok(ext(Ext::Delta(p + q))),
                    (x, Ext::Delta(s)) => x.shift(*s).map(ext),
                    (Ext::Delta(s), y) => y.shift(*s).map(ext),
                    _ => unsupported("+", a, b),
                };
            }
            number(a, b, "+", |x, y| Some(x + y), |x, y| x + y)
        }
    }
}

fn number(a: &Value, b: &Value, op: &str, int: impl Fn(BigInt, BigInt) -> Option<BigInt>, float: impl Fn(f64, f64) -> f64) -> R {
    if let (Some(x), Some(y)) = (big(a), big(b)) {
        if let Some(n) = int(x, y) {
            return Ok(n.into());
        }
    }
    match (a.as_float(), b.as_float()) {
        (Some(x), Some(y)) => Ok(Value::Float(float(x, y))),
        _ => unsupported(op, a, b),
    }
}

pub fn sub(a: &Value, b: &Value) -> R {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Ok(x.checked_sub(*y).map_or_else(|| (BigInt::from(*x) - *y).into(), Value::Int)),
        (Value::Set(_) | Value::Frozen(_), Value::Set(_) | Value::Frozen(_)) => {
            Ok(like(a, with_set(a, |x| with_set(b, |y| x.difference(y)))))
        }
        _ => {
            if let Some(r) = with_fraction(a, b, |x, y| x - y, |(a, b), (c, d)| fraction(a * d - c * b, b * d)) {
                return r;
            }
            if let (Value::Ext(x), Value::Ext(y)) = (a, b) {
                return match (x.as_ref(), y.as_ref()) {
                    (Ext::Delta(p), Ext::Delta(q)) => Ok(ext(Ext::Delta(p - q))),
                    (x, Ext::Delta(s)) => x.shift(-s).map(ext),
                    (Ext::Date(p), Ext::Date(q)) => Ok(ext(Ext::Delta((*p - *q).num_seconds()))),
                    (Ext::DateTime(p), Ext::DateTime(q)) => Ok(ext(Ext::Delta((*p - *q).num_seconds()))),
                    _ => unsupported("-", a, b),
                };
            }
            number(a, b, "-", |x, y| Some(x - y), |x, y| x - y)
        }
    }
}

/// A set of the same kind as `v`.
pub fn like(v: &Value, s: Set) -> Value {
    if matches!(v, Value::Frozen(_)) {
        Value::Frozen(Rc::new(s))
    } else {
        Value::set(s)
    }
}

fn repeat(items: &[Value], n: &Value) -> Vec<Value> {
    let n = n.as_int().unwrap_or(0).max(0) as usize;
    std::iter::repeat_n(items, n).flatten().cloned().collect()
}

pub fn mul(a: &Value, b: &Value) -> R {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Ok(x.checked_mul(*y).map_or_else(|| (BigInt::from(*x) * *y).into(), Value::Int)),
        (Value::Str(s), n) | (n, Value::Str(s)) if n.as_int().is_some() => {
            Ok(s.repeat(n.as_int().unwrap_or(0).max(0) as usize).into())
        }
        (Value::Tuple(s), n) | (n, Value::Tuple(s)) if n.as_int().is_some() => Ok(Value::tuple(repeat(s, n))),
        (Value::List(s), n) | (n, Value::List(s)) if n.as_int().is_some() => Ok(Value::list(repeat(&s.borrow(), n))),
        _ => {
            if let Some(r) = with_fraction(a, b, |x, y| x * y, |(a, b), (c, d)| fraction(a * c, b * d)) {
                return r;
            }
            if let (Value::Ext(e), n) | (n, Value::Ext(e)) = (a, b) {
                if let (Ext::Delta(s), Some(n)) = (e.as_ref(), n.as_int()) {
                    return Ok(ext(Ext::Delta(s * n)));
                }
            }
            number(a, b, "*", |x, y| Some(x * y), |x, y| x * y)
        }
    }
}

fn zero_division<T>() -> R<T> {
    Err(Exc::new(Kind::ZeroDivisionError, "division by zero"))
}

pub fn div(a: &Value, b: &Value) -> R {
    if let Some(r) = with_fraction(a, b, |x, y| x / y, |(a, b), (c, d)| fraction(a * d, b * c)) {
        return r;
    }
    match (a.as_float(), b.as_float()) {
        (Some(_), Some(0.0)) => zero_division(),
        (Some(x), Some(y)) if x.is_finite() && y.is_finite() => Ok(Value::Float(x / y)),
        (Some(_), Some(_)) => Err(Exc::new(Kind::OverflowError, "int too large to convert to float")),
        _ => unsupported("/", a, b),
    }
}

fn float_floor_div(x: f64, y: f64) -> (f64, f64) {
    let mut m = x % y;
    let mut d = (x - m) / y;
    if m != 0.0 && (y < 0.0) != (m < 0.0) {
        m += y;
        d -= 1.0;
    }
    let mut floor = d.floor();
    if d - floor > 0.5 {
        floor += 1.0;
    }
    (floor, if m == 0.0 { 0f64.copysign(y) } else { m })
}

/// (`a // b`, `a % b`), rounding toward minus infinity.
pub fn floor_div_mod(a: &Value, b: &Value) -> R<(Value, Value)> {
    if let (Value::Int(x), Value::Int(y)) = (a, b) {
        if *y == 0 {
            return zero_division();
        }
        if let (Some(mut q), Some(mut r)) = (x.checked_div(*y), x.checked_rem(*y)) {
            if r != 0 && (r < 0) != (*y < 0) {
                q -= 1;
                r += y;
            }
            return Ok((Value::Int(q), Value::Int(r)));
        }
    }
    if let (Some(x), Some(y)) = (big(a), big(b)) {
        if y.is_zero() {
            return zero_division();
        }
        let (mut q, mut r) = (&x / &y, &x % &y);
        if !r.is_zero() && r.is_negative() != y.is_negative() {
            q -= 1;
            r += &y;
        }
        return Ok((q.into(), r.into()));
    }
    if let (Value::Ext(e), Some(n)) = (a, b.as_int()) {
        if let Ext::Delta(s) = e.as_ref() {
            return Ok((ext(Ext::Delta(s.div_euclid(n))), Value::None));
        }
        if let Ext::Fraction(p, q) = e.as_ref() {
            let whole = p.div_euclid(q * n as i128);
            return Ok((BigInt::from(whole).into(), ext(fraction(p - whole * n as i128 * q, *q)?)));
        }
    }
    match (a.as_float(), b.as_float()) {
        (Some(_), Some(0.0)) => zero_division(),
        (Some(x), Some(y)) => {
            let (q, r) = float_floor_div(x, y);
            Ok((Value::Float(q), Value::Float(r)))
        }
        _ => unsupported("//", a, b),
    }
}

pub fn floor_div(a: &Value, b: &Value) -> R {
    floor_div_mod(a, b).map(|x| x.0)
}

pub fn rem(a: &Value, b: &Value) -> R {
    match a {
        Value::Str(s) => crate::methods::percent(s, b),
        _ => floor_div_mod(a, b).map(|x| x.1),
    }
}

pub fn pow(a: &Value, b: &Value) -> R {
    if let (Some(x), Some(y)) = (big(a), b.as_int()) {
        if (0..=100_000).contains(&y) {
            return Ok(x.pow(y as u32).into());
        }
    }
    match (a.as_float(), b.as_float()) {
        (Some(0.0), Some(y)) if y < 0.0 => zero_division(),
        (Some(x), Some(y)) => {
            let r = x.powf(y);
            if r.is_infinite() && x.is_finite() && y.is_finite() {
                return Err(Exc::new(Kind::OverflowError, "Numerical result out of range"));
            }
            // A fractional power of a negative number is complex in Python, which no rule accepts.
            if r.is_nan() && !x.is_nan() && !y.is_nan() {
                return value_error("complex result");
            }
            Ok(Value::Float(r))
        }
        _ => unsupported("**", a, b),
    }
}

pub fn neg(a: &Value) -> R {
    match a {
        Value::Float(f) => Ok(Value::Float(-f)),
        Value::Ext(e) => match e.as_ref() {
            Ext::Fraction(n, d) => Ok(ext(Ext::Fraction(-n, *d))),
            Ext::Delta(s) => Ok(ext(Ext::Delta(-s))),
            _ => type_error("bad operand type for unary -"),
        },
        a => match big(a) {
            Some(n) => Ok((-n).into()),
            None => type_error(format!("bad operand type for unary -: '{}'", a.type_name())),
        },
    }
}

/// `a | b`, for sets and numbers.
pub fn bit_or(a: &Value, b: &Value) -> R {
    match (a, b) {
        (Value::Set(_) | Value::Frozen(_), Value::Set(_) | Value::Frozen(_)) => {
            let mut out = with_set(a, Set::copy);
            if !is(a, b) {
                with_set(b, |b| out.merge(b));
            }
            Ok(like(a, out))
        }
        // Only the views of a dict reach here as lists: `d.items() | e.items()`.
        (Value::List(x), Value::List(y)) => {
            let mut out = Set::default();
            for v in x.borrow().iter().chain(y.borrow().iter()) {
                out.add(hash(v)?, v.clone());
            }
            Ok(Value::set(out))
        }
        (Value::Bool(x), Value::Bool(y)) => Ok(Value::Bool(x | y)),
        _ => match (a.as_int(), b.as_int()) {
            (Some(x), Some(y)) => Ok(Value::Int(x | y)),
            _ => unsupported("|", a, b),
        },
    }
}

pub fn bit_and(a: &Value, b: &Value) -> R {
    match (a, b) {
        (Value::Set(_) | Value::Frozen(_), Value::Set(_) | Value::Frozen(_)) => {
            Ok(like(a, if is(a, b) { with_set(a, Set::copy) } else { with_set(a, |x| with_set(b, |y| x.intersection(y))) }))
        }
        (Value::Bool(x), Value::Bool(y)) => Ok(Value::Bool(x & y)),
        _ => match (a.as_int(), b.as_int()) {
            (Some(x), Some(y)) => Ok(Value::Int(x & y)),
            _ => unsupported("&", a, b),
        },
    }
}

pub fn bit_xor(a: &Value, b: &Value) -> R {
    match (a, b) {
        (Value::Set(_) | Value::Frozen(_), Value::Set(_) | Value::Frozen(_)) => {
            Ok(like(a, with_set(a, |x| with_set(b, |y| x.symmetric_difference(y)))))
        }
        (Value::Bool(x), Value::Bool(y)) => Ok(Value::Bool(x ^ y)),
        _ => match (a.as_int(), b.as_int()) {
            (Some(x), Some(y)) => Ok(Value::Int(x ^ y)),
            _ => unsupported("^", a, b),
        },
    }
}

/// `a += b`: in place for a list, and in place for a string nothing else holds.
pub fn iadd(a: &mut Value, b: &Value) -> R<()> {
    if let Value::List(l) = a {
        let more = collect(b)?;
        l.borrow_mut().extend(more);
        return Ok(());
    }
    *a = add(a, b)?;
    Ok(())
}

pub fn ior(a: &mut Value, b: &Value) -> R<()> {
    if let (Value::Set(x), Value::Set(_) | Value::Frozen(_)) = (&*a, b) {
        if !is(a, b) {
            with_set(b, |b| x.borrow_mut().merge(b));
        }
        return Ok(());
    }
    *a = bit_or(a, b)?;
    Ok(())
}

pub fn iand(a: &mut Value, b: &Value) -> R<()> {
    let out = bit_and(a, b)?;
    replace_set(a, out);
    Ok(())
}

pub fn isub(a: &mut Value, b: &Value) -> R<()> {
    if let (Value::Set(x), Value::Set(_) | Value::Frozen(_)) = (&*a, b) {
        let gone: Vec<(i64, Value)> = with_set(b, |b| b.entries().map(|(h, k)| (h, k.clone())).collect());
        let mut x = x.borrow_mut();
        for (h, k) in &gone {
            x.discard(*h, k);
        }
        x.shake_out();
        return Ok(());
    }
    *a = sub(a, b)?;
    Ok(())
}

fn replace_set(a: &mut Value, out: Value) {
    if let (Value::Set(x), Value::Set(y)) = (&*a, &out) {
        *x.borrow_mut() = y.take();
        return;
    }
    *a = out;
}

/// Ordering of two values, None when they are unordered (a NaN, or sets).
pub fn compare(a: &Value, b: &Value) -> R<Option<Ordering>> {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Ok(Some(x.cmp(y))),
        (Value::Str(x), Value::Str(y)) => Ok(Some(x.as_bytes().cmp(y.as_bytes()))),
        (Value::Tuple(x), Value::Tuple(y)) => compare_items(x, y),
        (Value::List(x), Value::List(y)) => compare_items(&x.borrow(), &y.borrow()),
        (Value::Ext(x), Value::Ext(y)) => match (x.as_ref(), y.as_ref()) {
            (Ext::Date(x), Ext::Date(y)) => Ok(Some(x.cmp(y))),
            (Ext::DateTime(x), Ext::DateTime(y)) => Ok(Some(x.cmp(y))),
            (Ext::Delta(x), Ext::Delta(y)) => Ok(Some(x.cmp(y))),
            (Ext::Fraction(..) | Ext::Decimal(..), Ext::Fraction(..) | Ext::Decimal(..)) => {
                let ((a, b), (c, d)) = (to_fraction(a)?, to_fraction(b)?);
                Ok(Some((a * d).cmp(&(c * b))))
            }
            _ => unsupported("<", a, b),
        },
        _ if is_fraction(a) || is_fraction(b) => {
            if a.as_str().is_some() || b.as_str().is_some() || a.is_none() || b.is_none() {
                return unsupported("<", a, b);
            }
            let ((a, b), (c, d)) = (to_fraction(a)?, to_fraction(b)?);
            Ok(Some((a * d).cmp(&(c * b))))
        }
        _ => {
            if let (Some(x), Some(y)) = (big(a), big(b)) {
                return Ok(Some(x.cmp(&y)));
            }
            match (a.as_float(), b.as_float()) {
                (Some(x), Some(y)) => Ok(x.partial_cmp(&y)),
                _ => type_error(format!("'<' not supported between instances of '{}' and '{}'", a.type_name(), b.type_name())),
            }
        }
    }
}

fn compare_items(x: &[Value], y: &[Value]) -> R<Option<Ordering>> {
    for (a, b) in x.iter().zip(y) {
        if !eq(a, b) {
            return compare(a, b);
        }
    }
    Ok(Some(x.len().cmp(&y.len())))
}

fn sets(a: &Value, b: &Value) -> bool {
    matches!((a, b), (Value::Set(_) | Value::Frozen(_), Value::Set(_) | Value::Frozen(_)))
}

pub fn lt(a: &Value, b: &Value) -> R<bool> {
    if sets(a, b) {
        return Ok(with_set(a, |x| with_set(b, |y| x.len() < y.len() && x.is_subset(y))));
    }
    Ok(compare(a, b)? == Some(Ordering::Less))
}

pub fn le(a: &Value, b: &Value) -> R<bool> {
    if sets(a, b) {
        return Ok(with_set(a, |x| with_set(b, |y| x.is_subset(y))));
    }
    Ok(matches!(compare(a, b)?, Some(Ordering::Less | Ordering::Equal)))
}

pub fn gt(a: &Value, b: &Value) -> R<bool> {
    lt(b, a)
}

pub fn ge(a: &Value, b: &Value) -> R<bool> {
    le(b, a)
}

/// `item in container`.
pub fn contains(container: &Value, item: &Value) -> R<bool> {
    Ok(match container {
        Value::Str(s) => match item {
            Value::Str(t) => s.contains(&**t),
            t => return type_error(format!("'in <string>' requires string as left operand, not {}", t.type_name())),
        },
        Value::Tuple(t) => t.iter().any(|x| eq(x, item)),
        Value::List(l) => {
            let l = l.borrow();
            l.iter().any(|x| eq(x, item))
        }
        Value::Dict(d) => {
            let h = hash(item)?;
            d.borrow().get(h, item).is_some()
        }
        Value::Set(_) | Value::Frozen(_) => {
            // A set asked about a set looks for the frozenset of it.
            let h = match item {
                Value::Set(s) => s.borrow().hash(),
                item => hash(item)?,
            };
            with_set(container, |s| s.contains(h, item))
        }
        Value::Range(r) => match item.as_int() {
            Some(n) => {
                let (a, b, step) = **r;
                if step > 0 {
                    a <= n && n < b && (n - a) % step == 0
                } else {
                    b < n && n <= a && (a - n) % -step == 0
                }
            }
            None => false,
        },
        Value::Iter(_) => crate::iter::iter(container)?.any(|x| eq(&x, item)),
        v => return type_error(format!("argument of type '{}' is not iterable", v.type_name())),
    })
}

fn position(i: &Value, len: usize, what: &str) -> R<usize> {
    let Some(i) = i.as_int() else {
        return type_error(format!("{what} indices must be integers or slices, not {}", i.type_name()));
    };
    let at = if i < 0 { i + len as i64 } else { i };
    if at < 0 || at >= len as i64 {
        return Err(Exc::new(Kind::IndexError, format!("{what} index out of range")));
    }
    Ok(at as usize)
}

pub fn index(v: &Value, i: &Value) -> R {
    match v {
        Value::Dict(d) => {
            let h = hash(i)?;
            let found = d.borrow().get(h, i).cloned();
            found.ok_or_else(|| Exc::new(Kind::KeyError, repr(i)))
        }
        Value::List(l) => {
            let l = l.borrow();
            Ok(l[position(i, l.len(), "list")?].clone())
        }
        Value::Tuple(t) => Ok(t[position(i, t.len(), "tuple")?].clone()),
        Value::Str(s) => {
            let at = position(i, s.count(), "string")?;
            Ok(Value::Str(s.slice(at, at + 1)))
        }
        Value::Match(m) => crate::methods::match_group(m, i),
        Value::Range(r) => Ok(Value::Int(r.0 + r.2 * position(i, range_len(r) as usize, "range object")? as i64)),
        v => type_error(format!("'{}' object is not subscriptable", v.type_name())),
    }
}

/// The positions a slice takes from a sequence of `len`.
fn bounds(a: &Value, b: &Value, step: &Value, len: usize) -> R<(i64, i64, i64)> {
    let int = |v: &Value| match v {
        Value::None => Ok(None),
        v => match v.as_int() {
            Some(n) => Ok(Some(n)),
            None => type_error("slice indices must be integers or None or have an __index__ method"),
        },
    };
    let (len, step) = (len as i64, int(step)?.unwrap_or(1));
    if step == 0 {
        return value_error("slice step cannot be zero");
    }
    let (low, high) = if step > 0 { (0, len) } else { (-1, len - 1) };
    let fix = |v: Option<i64>, default: i64| match v {
        None => default,
        Some(n) if n < 0 => (n + len).max(low),
        Some(n) => n.min(high),
    };
    let start = fix(int(a)?, if step > 0 { low } else { high });
    let stop = fix(int(b)?, if step > 0 { high } else { low });
    Ok((start, stop, step))
}

pub fn slice(v: &Value, a: &Value, b: &Value, step: &Value) -> R {
    fn take(items: &[Value], r: (i64, i64, i64)) -> Vec<Value> {
        if r.2 == 1 {
            return if r.0 < r.1 { items[r.0 as usize..r.1 as usize].to_vec() } else { Vec::new() };
        }
        crate::iter::Iter::Range(r.0, r.1, r.2).filter_map(|i| i.as_int().and_then(|i| items.get(i as usize).cloned())).collect()
    }
    match v {
        Value::Str(s) => {
            let r = bounds(a, b, step, s.count())?;
            if r.2 == 1 {
                return Ok(Value::Str(s.slice(r.0 as usize, r.1.max(0) as usize)));
            }
            let out: String =
                crate::iter::Iter::Range(r.0, r.1, r.2).filter_map(|i| i.as_int()).map(|i| s.char_at(i as usize)).collect();
            Ok(out.into())
        }
        Value::Tuple(t) => Ok(Value::tuple(take(t, bounds(a, b, step, t.len())?))),
        Value::List(l) => {
            let l = l.borrow();
            Ok(Value::list(take(&l, bounds(a, b, step, l.len())?)))
        }
        Value::Ext(e) => match e.as_ref() {
            Ext::Bytes(x) => {
                let r = bounds(a, b, step, x.len())?;
                Ok(ext(Ext::Bytes(x[r.0 as usize..r.1.max(r.0) as usize].to_vec())))
            }
            _ => type_error("object is not subscriptable"),
        },
        v => type_error(format!("'{}' object is not subscriptable", v.type_name())),
    }
}

pub fn set_index(v: &Value, i: &Value, item: Value) -> R<()> {
    match v {
        Value::Dict(d) => {
            let h = hash(i)?;
            let old = d.borrow_mut().insert(h, i.clone(), item);
            drop(old);
            Ok(())
        }
        Value::List(l) => {
            let at = position(i, l.borrow().len(), "list assignment")?;
            l.borrow_mut()[at] = item;
            Ok(())
        }
        v => type_error(format!("'{}' object does not support item assignment", v.type_name())),
    }
}

pub fn set_slice(v: &Value, a: &Value, b: &Value, items: &Value) -> R<()> {
    let Value::List(l) = v else {
        return type_error("object does not support slice assignment");
    };
    let items = collect(items)?;
    let r = bounds(a, b, &Value::None, l.borrow().len())?;
    l.borrow_mut().splice(r.0 as usize..r.1.max(r.0) as usize, items);
    Ok(())
}

pub fn del_index(v: &Value, i: &Value) -> R<()> {
    match v {
        Value::Dict(d) => {
            let h = hash(i)?;
            let old = d.borrow_mut().remove(h, i);
            old.map(|_| ()).ok_or_else(|| Exc::new(Kind::KeyError, repr(i)))
        }
        Value::List(l) => {
            let at = position(i, l.borrow().len(), "list assignment")?;
            l.borrow_mut().remove(at);
            Ok(())
        }
        v => type_error(format!("'{}' object doesn't support item deletion", v.type_name())),
    }
}

/// The items of an unpacking assignment with `n` targets.
pub fn unpack(v: &Value, n: usize) -> R<Vec<Value>> {
    let items = collect(v)?;
    if items.len() != n {
        return value_error(format!("expected {n} values to unpack, got {}", items.len()));
    }
    Ok(items)
}

/// Unpacking with a starred target: `before` items, the rest as a list, then `after` items.
pub fn unpack_star(v: &Value, before: usize, after: usize) -> R<Vec<Value>> {
    let mut items = collect(v)?;
    if items.len() < before + after {
        return value_error("not enough values to unpack");
    }
    let end = items.len() - after;
    let middle: Vec<Value> = items.splice(before..end, [Value::Undef]).collect();
    items[before] = Value::list(middle);
    Ok(items)
}

pub fn len(v: &Value) -> R<usize> {
    Ok(match v {
        Value::Str(s) => s.count(),
        Value::Tuple(t) => t.len(),
        Value::List(l) => l.borrow().len(),
        Value::Dict(d) => d.borrow().len(),
        Value::Set(s) => s.borrow().len(),
        Value::Frozen(s) => s.len(),
        Value::Range(r) => range_len(r) as usize,
        v => return type_error(format!("object of type '{}' has no len()", v.type_name())),
    })
}

/// Compare with a literal without building a value for it.
pub fn eq_str(v: &Value, s: &str) -> bool {
    matches!(v, Value::Str(t) if **t == *s)
}

pub fn float_to_int(f: f64) -> R {
    if f.is_nan() {
        return value_error("cannot convert float NaN to integer");
    }
    match <BigInt as num_traits::FromPrimitive>::from_f64(f.trunc()) {
        Some(n) => Ok(n.into()),
        None => Err(Exc::new(Kind::OverflowError, "cannot convert float infinity to integer")),
    }
}

pub fn to_text(v: &Value) -> R<&Str> {
    v.as_str().map_or_else(|| type_error(format!("expected str, not {}", v.type_name())), Ok)
}

pub fn to_usize(v: &Value) -> usize {
    match v {
        Value::Big(n) => n.to_usize().unwrap_or(usize::MAX),
        v => v.as_int().unwrap_or(0).max(0) as usize,
    }
}
