//! What the generated modules use, under one name.

use std::cell::RefCell;
use std::rc::Rc;

pub use crate::builtins::{b, is_a, isinstance, B};
pub use crate::call::{
    call, def, g, g_checked, getattr, gset, import, import_from, import_module, k, namespace, set_global, setattr,
};
pub use crate::ext::arithmetic;
pub use crate::iter::{collect, generator, iter};
pub use crate::methods::method;
pub use crate::ops::{
    add, bit_and, bit_or, bit_xor, contains, del_index, div, eq_str, floor_div, ge, gt, iadd, iand, index, ior, isub, le, len,
    lt, mul, neg, pow, rem, set_index, set_slice, slice, sub, unpack, unpack_star,
};
pub use crate::set::{Dict, Set};
pub use crate::tr;
pub use crate::value::{eq, is, push_str, truthy, Class, Exc, Kind, Sig, Value as V, R};

use crate::ext::Ext;
use crate::value::{hash, to_str, type_error, with_set, Obj};

/// `?` inside a `try`: an error leaves the labelled block instead of the function.
#[macro_export]
macro_rules! tr {
    ($label:lifetime, $e:expr) => {
        match $e {
            Ok(v) => v,
            Err(e) => break $label Err(e),
        }
    };
}

/// A local shared with an inner function.
#[derive(Clone)]
pub struct Cell(Rc<RefCell<V>>);

pub fn cell(v: V) -> Cell {
    Cell(Rc::new(RefCell::new(v)))
}

impl Cell {
    pub fn get(&self) -> V {
        self.0.borrow().clone()
    }

    pub fn set(&self, v: V) {
        let old = self.0.replace(v);
        drop(old);
    }
}

/// A local that may not have been given a value on every path here.
pub fn bound(v: &V, name: &str) -> R {
    match v {
        V::Undef => unbound(name),
        v => Ok(v.clone()),
    }
}

#[cold]
pub fn unbound(name: &str) -> R {
    Err(Exc::new(Kind::NameError, format!("name '{name}' is not defined")))
}

#[cold]
pub fn exhausted() -> R {
    Err(Exc::new(Kind::StopIteration, ""))
}

pub fn is_none(v: &V) -> bool {
    matches!(v, V::None)
}

pub fn isa(v: &V, types: &[B]) -> bool {
    types.iter().any(|t| is_a(v, *t))
}

pub fn str(v: &V) -> V {
    V::Str(to_str(v))
}

pub fn push_format(out: &mut String, v: &V, spec: &V) -> R<()> {
    out.push_str(&crate::ext::format_spec(v, crate::ops::to_text(spec)?)?);
    Ok(())
}

pub fn lower(v: &V) -> R {
    match v {
        V::Str(s) => Ok(crate::methods::lower(s)),
        v => method(v, "lower", &[], &[]),
    }
}

pub fn split(v: &V) -> R {
    match v {
        V::Str(s) => Ok(V::list(crate::methods::split_words(s))),
        v => method(v, "split", &[], &[]),
    }
}

pub fn strip(v: &V) -> R {
    method(v, "strip", &[], &[])
}

pub fn get(v: &V, key: &V) -> R {
    match v {
        V::Dict(d) => {
            let h = hash(key)?;
            Ok(d.borrow().get(h, key).cloned().unwrap_or(V::None))
        }
        v => method(v, "get", std::slice::from_ref(key), &[]),
    }
}

pub fn join(sep: &V, items: Vec<V>) -> R {
    method(sep, "join", &[V::list(items)], &[])
}

pub fn set(items: Vec<V>) -> R {
    let mut out = Set::default();
    for item in items {
        set_put(&mut out, item)?;
    }
    Ok(V::set(out))
}

pub fn set_put(set: &mut Set, v: V) -> R<()> {
    set.add(hash(&v)?, v);
    Ok(())
}

pub fn freeze(set: Set) -> V {
    // `frozenset(generator)` adds straight to the new set.
    V::Frozen(Rc::new(set))
}

/// A set display of constants. CPython keeps one of three or more as a frozenset in the compiled
/// file, so its items are hashed in twice before the set the program sees is copied from it.
pub fn const_set(items: &V, stored: bool) -> V {
    let mut out = Set::default();
    if let V::Tuple(items) = items {
        for item in items.iter() {
            out.add(hash(item).unwrap_or(0), item.clone());
        }
    }
    if stored {
        let mut read = Set::default();
        for (h, item) in out.entries() {
            read.add(h, item.clone());
        }
        out = read.copy();
    }
    V::set(out)
}

pub fn dict_put(d: &mut Dict, key: V, v: V) -> R<()> {
    d.insert(hash(&key)?, key, v);
    Ok(())
}

pub fn dict_update(d: &mut Dict, more: &V) -> R<()> {
    let V::Dict(more) = more else {
        return type_error(format!("'{}' object is not a mapping", more.type_name()));
    };
    for (h, key, v) in more.borrow().hashed() {
        d.insert(h, key.clone(), v.clone());
    }
    Ok(())
}

/// The arguments of `f(**mapping)`.
pub fn keywords(v: &V) -> R<Vec<(&'static str, V)>> {
    let V::Dict(d) = v else {
        return type_error("argument after ** must be a mapping");
    };
    let mut out = Vec::new();
    for (key, v) in d.borrow().iter() {
        out.push((intern(crate::ops::to_text(key)?), v.clone()));
    }
    Ok(out)
}

/// Names passed by keyword come from a small fixed vocabulary, so each is kept once for good.
fn intern(s: &str) -> &'static str {
    thread_local! {
        static NAMES: RefCell<std::collections::HashSet<&'static str>> = RefCell::default();
    }
    NAMES.with_borrow_mut(|names| match names.get(s) {
        Some(s) => s,
        None => {
            let s: &'static str = Box::leak(s.into());
            names.insert(s);
            s
        }
    })
}

/// The default a function was defined with for one of its parameters.
pub fn default(slot: u32, i: usize) -> V {
    match g(slot) {
        V::Func(f) => f.defaults.get(i).cloned().unwrap_or(V::None),
        _ => V::None,
    }
}

/// A module-level `re.compile`: parsed when it is first used.
pub fn pattern(source: &V, flags: &V) -> R {
    crate::builtins::lazy_pattern(source, flags.as_int().unwrap_or(0))
}

/// `functools.lru_cache(maxsize=None)`.
pub fn cached(f: V) -> V {
    static SIG: Sig = Sig { name: "cached", params: &[], positional: 0, vararg: true, kwarg: false };
    let seen = RefCell::new(Dict::default());
    def(&SIG, vec![], move |a| {
        let h = hash(&a[0])?;
        if let Some(v) = seen.borrow().get(h, &a[0]) {
            return Ok(v.clone());
        }
        let v = call(&f, &collect(&a[0])?, &[])?;
        seen.borrow_mut().insert(h, a[0].clone(), v.clone());
        Ok(v)
    })
}

/// Work out `ast.parse(expression)`.
pub fn evaluate(v: &V) -> R {
    match v {
        V::Ext(e) => match e.as_ref() {
            Ext::Expression(text) => arithmetic(text),
            _ => type_error("not an expression"),
        },
        _ => type_error("not an expression"),
    }
}

/// `pkgutil.iter_modules` over a package: objects with a `name`.
pub fn module_infos(package: u16) -> V {
    static INFO: Class = Class { name: "ModuleInfo", methods: &[] };
    let info = |name: &'static str| V::Obj(Rc::new(Obj { class: &INFO, fields: RefCell::new(vec![("name", name.into())]) }));
    V::list(crate::call::iter_modules(package).into_iter().map(info).collect())
}

/// How deep the calls are, for as long as it is held.
pub struct Depth;

thread_local! {
    static DEPTH: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Python's limit on nested calls. A rule that calls itself for ever is caught by its caller there,
/// and has to be here too.
#[inline]
pub fn enter() -> R<Depth> {
    let depth = DEPTH.get();
    if depth >= 1000 {
        return Err(Exc::new(Kind::RuntimeError, "maximum recursion depth exceeded"));
    }
    DEPTH.set(depth + 1);
    Ok(Depth)
}

impl Drop for Depth {
    #[inline]
    fn drop(&mut self) {
        DEPTH.set(DEPTH.get() - 1);
    }
}

/// Whether `a & b` holds anything, without building it when both are sets.
#[inline]
pub fn meets(a: &V, b: &V) -> R<bool> {
    match (a, b) {
        (V::Set(_) | V::Frozen(_), V::Set(_) | V::Frozen(_)) => {
            Ok(is(a, b) && truthy(a) || !is(a, b) && with_set(a, |x| with_set(b, |y| x.meets(y))))
        }
        _ => Ok(truthy(&bit_and(a, b)?)),
    }
}

/// What a function answered to each argument.
#[derive(Default)]
pub struct Answers(RefCell<Dict>);

impl Answers {
    pub fn get(&self, key: &V, work: impl FnOnce() -> R) -> R {
        let h = hash(key)?;
        if let Some(known) = self.0.borrow().get(h, key).cloned() {
            return Ok(known);
        }
        let answer = work()?;
        if self.0.borrow().len() >= 100_000 {
            // What people type goes in as well, so a chat that never ends has to let go of some.
            self.0.borrow_mut().clear();
        }
        self.0.borrow_mut().insert(h, key.clone(), answer.clone());
        Ok(answer)
    }
}
