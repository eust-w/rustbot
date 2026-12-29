//! The standard-library objects the bot uses: dates, fractions, decimals and random generators.

use std::cell::RefCell;

use chrono::{Datelike, Duration, NaiveDate, NaiveDateTime, Timelike};
use num_bigint::BigInt;

use crate::random::Random;
use crate::value::{float_repr, type_error, value_error, Exc, Kind, Value, R};

pub enum Ext {
    Date(NaiveDate),
    /// An aware time in UTC; the bot asks for no other zone.
    DateTime(NaiveDateTime),
    /// Whole seconds.
    Delta(i64),
    Fraction(i128, i128),
    /// `coefficient * 10 ** exponent`.
    Decimal(i128, i32),
    Random(RefCell<Random>),
    State(Random),
    Bytes(Vec<u8>),
    /// `ast.parse(text)`, kept as its text until it is worked out.
    Expression(String),
    Utc,
}

pub const DAY: i64 = 86400;

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

pub fn fraction(n: i128, d: i128) -> R<Ext> {
    if d == 0 {
        return Err(Exc::new(Kind::ZeroDivisionError, "Fraction(n, 0)"));
    }
    let g = gcd(n, d) * d.signum();
    Ok(Ext::Fraction(n / g, d / g))
}

fn overflow<T>() -> R<T> {
    Err(Exc::new(Kind::OverflowError, "fraction out of range"))
}

/// A number as an exact fraction.
pub fn to_fraction(v: &Value) -> R<(i128, i128)> {
    match v {
        Value::Int(n) => Ok((*n as i128, 1)),
        Value::Bool(b) => Ok((*b as i128, 1)),
        Value::Float(f) => {
            if !f.is_finite() {
                return value_error("cannot convert to Fraction");
            }
            let (mut x, mut d) = (*f, 1i128);
            while x.fract() != 0.0 {
                x *= 2.0;
                d = match d.checked_mul(2) {
                    Some(d) => d,
                    None => return overflow(),
                };
            }
            match fraction(x as i128, d)? {
                Ext::Fraction(n, d) => Ok((n, d)),
                _ => overflow(),
            }
        }
        Value::Str(s) => {
            let s = s.trim();
            let bad = || Exc::new(Kind::ValueError, format!("Invalid literal for Fraction: '{s}'"));
            let (neg, body) = match s.strip_prefix('-') {
                Some(rest) => (true, rest),
                None => (false, s.strip_prefix('+').unwrap_or(s)),
            };
            let digits = |t: &str| t.bytes().all(|b| b.is_ascii_digit());
            let (n, d) = if let Some((a, b)) = body.split_once('/') {
                if a.is_empty() || b.is_empty() || !digits(a) || !digits(b) {
                    return Err(bad());
                }
                (a.parse::<i128>().map_err(|_| bad())?, b.parse::<i128>().map_err(|_| bad())?)
            } else {
                let (mantissa, exp) = match body.split_once(['e', 'E']) {
                    Some((m, e)) => (m, e.parse::<i32>().map_err(|_| bad())?),
                    None => (body, 0),
                };
                let (a, b) = mantissa.split_once('.').unwrap_or((mantissa, ""));
                if (a.is_empty() && b.is_empty()) || !digits(a) || !digits(b) {
                    return Err(bad());
                }
                let n: i128 = format!("0{a}{b}").parse().map_err(|_| bad())?;
                let power = exp - b.len() as i32;
                let scale = 10i128.checked_pow(power.unsigned_abs()).ok_or_else(bad)?;
                if power >= 0 {
                    (n.checked_mul(scale).ok_or_else(bad)?, 1)
                } else {
                    (n, scale)
                }
            };
            match fraction(if neg { -n } else { n }, d)? {
                Ext::Fraction(n, d) => Ok((n, d)),
                _ => overflow(),
            }
        }
        Value::Ext(e) => match e.as_ref() {
            Ext::Fraction(n, d) => Ok((*n, *d)),
            Ext::Decimal(c, e) => {
                let scale = 10i128.pow(e.unsigned_abs());
                match if *e >= 0 { fraction(c * scale, 1)? } else { fraction(*c, scale)? } {
                    Ext::Fraction(n, d) => Ok((n, d)),
                    _ => overflow(),
                }
            }
            _ => type_error("argument should be a number"),
        },
        v => type_error(format!("argument should be a string or a Rational instance, not {}", v.type_name())),
    }
}

pub fn limit_denominator(n: i128, d: i128, max: i128) -> R<Ext> {
    if d <= max {
        return Ok(Ext::Fraction(n, d));
    }
    let (mut p0, mut q0, mut p1, mut q1) = (0i128, 1i128, 1i128, 0i128);
    let (mut a, mut b) = (n, d);
    loop {
        let t = a.div_euclid(b);
        let q2 = q0 + t * q1;
        if q2 > max {
            break;
        }
        (p0, q0, p1, q1) = (p1, q1, p0 + t * p1, q2);
        (a, b) = (b, a - t * b);
    }
    let k = (max - q0) / q1;
    let (bn, bd) = (p0 + k * p1, q0 + k * q1);
    // |p1/q1 - n/d| <= |bn/bd - n/d|
    let near = (p1 * d - n * q1).abs();
    let far = (bn * d - n * bd).abs();
    match (near.checked_mul(bd), far.checked_mul(q1)) {
        (Some(a), Some(b)) if a <= b => fraction(p1, q1),
        (Some(_), Some(_)) => fraction(bn, bd),
        _ => overflow(),
    }
}

pub fn parse_decimal(s: &str) -> R<Ext> {
    let bad = || Exc::new(Kind::Exception, "decimal.InvalidOperation");
    let s = s.trim();
    let (sign, body) = match s.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, s.strip_prefix('+').unwrap_or(s)),
    };
    let (mantissa, exp) = match body.split_once(['e', 'E']) {
        Some((m, e)) => (m, e.parse::<i32>().map_err(|_| bad())?),
        None => (body, 0),
    };
    let (a, b) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    if a.is_empty() && b.is_empty() {
        return Err(bad());
    }
    let digits: String = a.chars().chain(b.chars()).collect();
    let n: i128 = digits.parse().map_err(|_| bad())?;
    Ok(Ext::Decimal(sign * n, exp - b.len() as i32))
}

/// `Decimal.quantize(..., rounding=ROUND_HALF_UP)`.
pub fn quantize(c: i128, e: i32, to: i32) -> R<Ext> {
    if to <= e {
        let scale = 10i128.checked_pow((e - to) as u32).and_then(|s| c.checked_mul(s));
        return match scale {
            Some(c) => Ok(Ext::Decimal(c, to)),
            None => Err(Exc::new(Kind::Exception, "decimal.InvalidOperation")),
        };
    }
    let Some(scale) = 10i128.checked_pow((to - e) as u32) else {
        return Ok(Ext::Decimal(0, to));
    };
    let q = (c.abs() + scale / 2) / scale;
    Ok(Ext::Decimal(q * c.signum(), to))
}

pub fn decimal_text(c: i128, e: i32) -> String {
    let digits = c.abs().to_string();
    let sign = if c < 0 { "-" } else { "" };
    if e >= 0 {
        return format!("{sign}{digits}{}", "0".repeat(e as usize));
    }
    let places = (-e) as usize;
    let digits = format!("{digits:0>width$}", width = places + 1);
    let (a, b) = digits.split_at(digits.len() - places);
    format!("{sign}{a}.{b}")
}

impl Ext {
    pub fn type_name(&self) -> &'static str {
        match self {
            Ext::Date(_) => "datetime.date",
            Ext::DateTime(_) => "datetime.datetime",
            Ext::Delta(_) => "datetime.timedelta",
            Ext::Fraction(..) => "Fraction",
            Ext::Decimal(..) => "decimal.Decimal",
            Ext::Random(_) => "Random",
            Ext::State(_) => "tuple",
            Ext::Bytes(_) => "bytes",
            Ext::Expression(_) => "Expression",
            Ext::Utc => "datetime.timezone",
        }
    }

    pub fn truthy(&self) -> bool {
        match self {
            Ext::Delta(s) => *s != 0,
            Ext::Fraction(n, _) | Ext::Decimal(n, _) => *n != 0,
            Ext::Bytes(b) => !b.is_empty(),
            _ => true,
        }
    }

    pub fn equals(&self, other: &Ext) -> bool {
        match (self, other) {
            (Ext::Date(a), Ext::Date(b)) => a == b,
            (Ext::DateTime(a), Ext::DateTime(b)) => a == b,
            (Ext::Delta(a), Ext::Delta(b)) => a == b,
            (Ext::Fraction(a, b), Ext::Fraction(c, d)) => a == c && b == d,
            (Ext::Decimal(a, x), Ext::Decimal(b, y)) => {
                let low = *x.min(y);
                let scale = |c: i128, e: i32| 10i128.checked_pow((e - low) as u32).and_then(|s| c.checked_mul(s));
                scale(*a, *x) == scale(*b, *y)
            }
            _ => false,
        }
    }

    pub fn equals_number(&self, n: &Value) -> bool {
        match self {
            Ext::Fraction(a, b) => match n {
                Value::Float(f) => *a as f64 / *b as f64 == *f,
                Value::Int(_) | Value::Bool(_) => to_fraction(n).is_ok_and(|n| n == (*a, *b)),
                _ => false,
            },
            _ => false,
        }
    }

    pub fn hash(&self) -> i64 {
        match self {
            Ext::Date(d) => d.num_days_from_ce() as i64,
            Ext::DateTime(d) => d.and_utc().timestamp(),
            Ext::Delta(s) => *s,
            Ext::Fraction(n, 1) | Ext::Decimal(n, 0) => *n as i64,
            Ext::Fraction(n, d) => (*n as i64).wrapping_mul(31).wrapping_add(*d as i64),
            Ext::Decimal(n, e) => (*n as i64).wrapping_mul(31).wrapping_add(*e as i64),
            _ => 0,
        }
    }

    pub fn repr(&self) -> String {
        match self {
            Ext::Date(d) => format!("datetime.date({}, {}, {})", d.year(), d.month(), d.day()),
            Ext::Fraction(n, d) => format!("Fraction({n}, {d})"),
            Ext::Decimal(c, e) => format!("Decimal('{}')", decimal_text(*c, *e)),
            Ext::Delta(s) => format!("datetime.timedelta(days={}, seconds={})", s.div_euclid(DAY), s.rem_euclid(DAY)),
            e => format!("<{}>", e.type_name()),
        }
    }

    pub fn display(&self) -> String {
        match self {
            Ext::Date(d) => d.format("%Y-%m-%d").to_string(),
            Ext::DateTime(d) => d.format("%Y-%m-%d %H:%M:%S+00:00").to_string(),
            Ext::Fraction(n, 1) => n.to_string(),
            Ext::Fraction(n, d) => format!("{n}/{d}"),
            Ext::Decimal(c, e) => decimal_text(*c, *e),
            e => e.repr(),
        }
    }

    pub fn date(&self) -> Option<NaiveDate> {
        match self {
            Ext::Date(d) => Some(*d),
            Ext::DateTime(d) => Some(d.date()),
            _ => None,
        }
    }

    pub fn getattr(&self, name: &str) -> Option<Value> {
        let int = |n: i64| Some(Value::Int(n));
        if let Some(d) = self.date() {
            match name {
                "year" => return int(d.year() as i64),
                "month" => return int(d.month() as i64),
                "day" => return int(d.day() as i64),
                _ => {}
            }
        }
        match (self, name) {
            (Ext::DateTime(d), "hour") => int(d.hour() as i64),
            (Ext::DateTime(d), "minute") => int(d.minute() as i64),
            (Ext::DateTime(d), "second") => int(d.second() as i64),
            (Ext::Delta(s), "days") => int(s.div_euclid(DAY)),
            (Ext::Delta(s), "seconds") => int(s.rem_euclid(DAY)),
            (Ext::Fraction(n, _), "numerator") => Some(Value::from(BigInt::from(*n))),
            (Ext::Fraction(_, d), "denominator") => Some(Value::from(BigInt::from(*d))),
            _ => None,
        }
    }

    /// Move a date or a time by a number of seconds.
    pub fn shift(&self, seconds: i64) -> R<Ext> {
        let out = match self {
            Ext::Date(d) => d.checked_add_signed(Duration::days(seconds.div_euclid(DAY))).map(Ext::Date),
            Ext::DateTime(d) => d.checked_add_signed(Duration::seconds(seconds)).map(Ext::DateTime),
            _ => return type_error("unsupported operand type(s) for +"),
        };
        match out {
            Some(e) if e.date().is_some_and(|d| (1..=9999).contains(&d.year())) => Ok(e),
            _ => Err(Exc::new(Kind::OverflowError, "date value out of range")),
        }
    }
}

pub fn date(year: i64, month: i64, day: i64) -> R<Ext> {
    if !(1..=9999).contains(&year) {
        return value_error(format!("year {year} is out of range"));
    }
    if !(1..=12).contains(&month) {
        return value_error("month must be in 1..12");
    }
    match NaiveDate::from_ymd_opt(year as i32, month as u32, day.clamp(0, 99) as u32) {
        Some(d) => Ok(Ext::Date(d)),
        None => value_error("day is out of range for month"),
    }
}

/// Work out a line of arithmetic the way `eval` would, over the grammar `[0-9+\-*/().\s]`.
pub fn arithmetic(text: &str) -> R {
    // Leading blanks are an indentation the parser strips; a line break inside ends the expression.
    let text = text.trim_start_matches([' ', '\t']);
    let mut p = Arithmetic { src: text.as_bytes(), pos: 0, depth: 0 };
    let v = p.sum()?;
    while p.pos < p.src.len() && p.src[p.pos].is_ascii_whitespace() {
        p.pos += 1;
    }
    if p.pos < p.src.len() {
        return p.bad();
    }
    Ok(v)
}

struct Arithmetic<'a> {
    src: &'a [u8],
    pos: usize,
    depth: usize,
}

impl Arithmetic<'_> {
    fn bad<T>(&self) -> R<T> {
        Err(Exc::new(Kind::SyntaxError, "invalid syntax"))
    }

    fn peek(&mut self) -> u8 {
        while self.pos < self.src.len()
            && (matches!(self.src[self.pos], b' ' | b'\t' | 12)
                || (self.depth > 0 && matches!(self.src[self.pos], b'\n' | b'\r')))
        {
            self.pos += 1;
        }
        self.src.get(self.pos).copied().unwrap_or(0)
    }

    fn sum(&mut self) -> R {
        let mut left = self.product()?;
        loop {
            let c = self.peek();
            if c != b'+' && c != b'-' {
                return Ok(left);
            }
            self.pos += 1;
            let right = self.product()?;
            left = if c == b'+' { crate::ops::add(&left, &right)? } else { crate::ops::sub(&left, &right)? };
        }
    }

    fn product(&mut self) -> R {
        let mut left = self.unary()?;
        loop {
            match self.peek() {
                b'*' if self.src.get(self.pos + 1) != Some(&b'*') => {
                    self.pos += 1;
                    let right = self.unary()?;
                    left = crate::ops::mul(&left, &right)?;
                }
                b'/' if self.src.get(self.pos + 1) == Some(&b'/') => {
                    // Floor division is not one of the operators the bot works out.
                    self.pos += 2;
                    self.unary()?;
                    return value_error("not arithmetic");
                }
                b'/' => {
                    self.pos += 1;
                    let right = self.unary()?;
                    left = crate::ops::div(&left, &right)?;
                }
                _ => return Ok(left),
            }
        }
    }

    fn unary(&mut self) -> R {
        match self.peek() {
            b'-' => {
                self.pos += 1;
                let v = self.unary()?;
                crate::ops::neg(&v)
            }
            b'+' => {
                self.pos += 1;
                self.unary()
            }
            _ => self.power(),
        }
    }

    fn power(&mut self) -> R {
        let base = self.atom()?;
        if self.peek() == b'*' && self.src.get(self.pos + 1) == Some(&b'*') {
            self.pos += 2;
            let exp = self.unary()?;
            if exp.as_float().is_some_and(|e| e.abs() > 64.0) {
                return value_error("exponent too large");
            }
            return crate::ops::pow(&base, &exp);
        }
        Ok(base)
    }

    fn atom(&mut self) -> R {
        let c = self.peek();
        if c == b'(' {
            self.pos += 1;
            self.depth += 1;
            let v = self.sum()?;
            if self.peek() != b')' {
                return self.bad();
            }
            self.depth -= 1;
            self.pos += 1;
            return Ok(v);
        }
        let start = self.pos;
        while self.src.get(self.pos).is_some_and(|c| c.is_ascii_digit() || *c == b'.') {
            self.pos += 1;
        }
        let s = std::str::from_utf8(&self.src[start..self.pos]).unwrap_or("");
        if s.is_empty() || s == "." || s.matches('.').count() > 1 {
            return self.bad();
        }
        if s.contains('.') {
            return s.parse().map(Value::Float).or_else(|_| self.bad());
        }
        if s.len() > 1 && s.starts_with('0') && s.bytes().any(|b| b != b'0') {
            return self.bad();
        }
        s.parse::<BigInt>().map(Value::from).or_else(|_| self.bad())
    }
}

/// `format(value, spec)` for the specs the bot writes.
pub fn format_spec(v: &Value, spec: &str) -> R<String> {
    if spec.is_empty() {
        let mut out = String::new();
        crate::value::push_str(&mut out, v);
        return Ok(out);
    }
    if let Value::Ext(e) = v {
        if let Some(d) = e.date() {
            return Ok(d.format(spec).to_string());
        }
        if let (Ext::Decimal(c, e), "f") = (e.as_ref(), spec) {
            return Ok(decimal_text(*c, *e));
        }
        return type_error("unsupported format string");
    }
    let b = spec.as_bytes();
    let mut i = 0;
    let (mut fill, mut align) = (' ', None);
    if b.len() > 1 && matches!(b[1], b'<' | b'>' | b'^') {
        fill = b[0] as char;
        align = Some(b[1]);
        i = 2;
    } else if matches!(b[0], b'<' | b'>' | b'^') {
        align = Some(b[0]);
        i = 1;
    }
    let plus = b.get(i) == Some(&b'+');
    if plus {
        i += 1;
    }
    if b.get(i) == Some(&b'0') && align.is_none() {
        fill = '0';
        i += 1;
    }
    let number = |i: &mut usize| {
        let start = *i;
        while b.get(*i).is_some_and(u8::is_ascii_digit) {
            *i += 1;
        }
        spec[start..*i].parse::<usize>().ok()
    };
    let width = number(&mut i).unwrap_or(0);
    let comma = b.get(i) == Some(&b',');
    if comma {
        i += 1;
    }
    let mut precision = None;
    if b.get(i) == Some(&b'.') {
        i += 1;
        precision = number(&mut i);
    }
    let kind = b.get(i).copied();
    let mut s = match v {
        Value::Str(s) => {
            if !matches!(kind, None | Some(b's')) || comma {
                return value_error(format!("Unknown format code '{spec}' for object of type 'str'"));
            }
            match precision {
                Some(p) => s.chars().take(p).collect(),
                None => s.to_string(),
            }
        }
        _ => {
            let int = matches!(v, Value::Int(_) | Value::Bool(_) | Value::Big(_));
            let Some(f) = v.as_float() else {
                return type_error(format!("unsupported format string passed to {}.__format__", v.type_name()));
            };
            match kind {
                None | Some(b'd') if int => match v {
                    Value::Bool(b) => (*b as i64).to_string(),
                    v => crate::value::repr(v),
                },
                Some(b'd') => return value_error("Unknown format code 'd' for object of type 'float'"),
                Some(b'f') => format!("{f:.*}", precision.unwrap_or(6)),
                Some(b'%') => format!("{:.*}%", precision.unwrap_or(6), f * 100.0),
                Some(b'g') => general(f, precision.unwrap_or(6)),
                None => match precision {
                    Some(p) => general(f, p),
                    None => float_repr(f),
                },
                _ => return value_error(format!("Unknown format code in '{spec}'")),
            }
        }
    };
    if comma {
        s = group_thousands(&s);
    }
    if plus && !s.starts_with('-') {
        s.insert(0, '+');
    }
    let len = s.chars().count();
    if len < width {
        let pad = width - len;
        let align = align.unwrap_or(if v.as_str().is_some() { b'<' } else { b'>' });
        let make = |n: usize| std::iter::repeat_n(fill, n).collect::<String>();
        s = match align {
            b'<' => s + &make(pad),
            b'^' => make(pad / 2) + &s + &make(pad - pad / 2),
            _ if fill == '0' && s.starts_with('-') => format!("-{}{}", make(pad), &s[1..]),
            _ => make(pad) + &s,
        };
    }
    Ok(s)
}

fn group_thousands(s: &str) -> String {
    let (sign, body) = s.strip_prefix('-').map_or(("", s), |b| ("-", b));
    let end = body.find(['.', 'e', '%']).unwrap_or(body.len());
    let (whole, rest) = body.split_at(end);
    let mut out = String::from(sign);
    for (i, c) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    out + rest
}

/// C's `%.*g`.
pub fn general(f: f64, precision: usize) -> String {
    let p = precision.max(1);
    if !f.is_finite() {
        return float_repr(f);
    }
    if f == 0.0 {
        return "0".into();
    }
    let sci = format!("{:.*e}", p - 1, f);
    let (digits, exp) = sci.split_once('e').unwrap_or((&sci, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let trim = |s: &str| {
        if s.contains('.') {
            s.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            s.to_string()
        }
    };
    if exp < -4 || exp >= p as i32 {
        format!("{}e{}{:02}", trim(digits), if exp < 0 { '-' } else { '+' }, exp.abs())
    } else {
        trim(&format!("{f:.*}", (p as i32 - 1 - exp).max(0) as usize))
    }
}
