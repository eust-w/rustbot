//! Iteration over any value, live where Python's is live.

use std::cell::RefCell;
use std::rc::Rc;

use crate::ext::Ext;
use crate::set::{Dict, Set};
use crate::text::Str;
use crate::value::{type_error, Value, R};

pub enum Iter {
    Tuple(Rc<Vec<Value>>, usize),
    List(Rc<RefCell<Vec<Value>>>, usize),
    Str(Str, usize),
    Dict(Rc<RefCell<Dict>>, usize),
    Set(Rc<RefCell<Set>>, usize),
    Frozen(Rc<Set>, usize),
    Range(i64, i64, i64),
    Owned(std::vec::IntoIter<Value>),
    Shared(Rc<RefCell<Iter>>),
}

pub fn range_len(r: &(i64, i64, i64)) -> i64 {
    let (a, b, step) = *r;
    if step > 0 && a < b {
        (b - a - 1) / step + 1
    } else if step < 0 && a > b {
        (a - b - 1) / -step + 1
    } else {
        0
    }
}

impl Iterator for Iter {
    type Item = Value;

    #[inline]
    fn next(&mut self) -> Option<Value> {
        match self {
            Iter::Tuple(items, at) => {
                let v = items.get(*at)?.clone();
                *at += 1;
                Some(v)
            }
            Iter::List(items, at) => {
                let v = items.borrow().get(*at)?.clone();
                *at += 1;
                Some(v)
            }
            Iter::Str(s, at) => {
                if *at >= s.count() {
                    return None;
                }
                *at += 1;
                Some(Value::Str(s.slice(*at - 1, *at)))
            }
            Iter::Dict(d, at) => {
                let (next, k, _) = d.borrow().next_from(*at)?;
                *at = next;
                Some(k)
            }
            Iter::Set(s, at) => {
                let (next, k) = s.borrow().next_from(*at)?;
                *at = next;
                Some(k)
            }
            Iter::Frozen(s, at) => {
                let (next, k) = s.next_from(*at)?;
                *at = next;
                Some(k)
            }
            Iter::Range(at, stop, step) => {
                if (*step > 0 && *at < *stop) || (*step < 0 && *at > *stop) {
                    *at += *step;
                    Some(Value::Int(*at - *step))
                } else {
                    None
                }
            }
            Iter::Owned(items) => items.next(),
            Iter::Shared(it) => it.borrow_mut().next(),
        }
    }
}

pub fn iter(v: &Value) -> R<Iter> {
    Ok(match v {
        Value::Tuple(t) => Iter::Tuple(t.clone(), 0),
        Value::List(l) => Iter::List(l.clone(), 0),
        Value::Str(s) => Iter::Str(s.clone(), 0),
        Value::Dict(d) => Iter::Dict(d.clone(), 0),
        Value::Set(s) => Iter::Set(s.clone(), 0),
        Value::Frozen(s) => Iter::Frozen(s.clone(), 0),
        Value::Range(r) => Iter::Range(r.0, r.1, r.2),
        Value::Iter(it) => Iter::Shared(it.clone()),
        Value::Ext(e) if matches!(e.as_ref(), Ext::Bytes(_)) => match e.as_ref() {
            Ext::Bytes(b) => Iter::Owned(b.iter().map(|b| Value::Int(*b as i64)).collect::<Vec<_>>().into_iter()),
            _ => unreachable!(),
        },
        v => return type_error(format!("'{}' object is not iterable", v.type_name())),
    })
}

/// A generator that has already run: the bot's generators have no effects a caller could see.
pub fn generator(items: Vec<Value>) -> Value {
    Value::Iter(Rc::new(RefCell::new(Iter::Owned(items.into_iter()))))
}

pub fn collect(v: &Value) -> R<Vec<Value>> {
    Ok(match v {
        Value::Tuple(t) => t.as_ref().clone(),
        Value::List(l) => l.borrow().clone(),
        v => iter(v)?.collect(),
    })
}
