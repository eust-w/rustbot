//! Functions, classes, modules and the names they hold.

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use crate::builtins::Kw;
use crate::set::Dict;
use crate::value::*;

/// Line up a call's arguments with a function's parameters.
fn bind(sig: &Sig, defaults: &[Value], args: &[Value], kw: Kw) -> R<Vec<Value>> {
    let bad = |what: String| type_error(format!("{}() {what}", sig.name));
    let mut out = vec![Value::Undef; sig.params.len()];
    let given = args.len().min(sig.positional);
    out[..given].clone_from_slice(&args[..given]);
    if args.len() > given && !sig.vararg {
        return bad(format!("takes {} positional arguments but {} were given", sig.positional, args.len()));
    }
    let mut extra = Dict::default();
    for (k, v) in kw {
        match sig.params.iter().position(|p| p == k) {
            Some(i) if matches!(out[i], Value::Undef) => out[i] = v.clone(),
            Some(_) => return bad(format!("got multiple values for argument '{k}'")),
            None if sig.kwarg => {
                let k = Value::from(*k);
                extra.insert(hash(&k)?, k, v.clone());
            }
            None => return bad(format!("got an unexpected keyword argument '{k}'")),
        }
    }
    for (i, v) in out.iter_mut().enumerate() {
        if matches!(v, Value::Undef) {
            match defaults.get(i) {
                Some(d) if !matches!(d, Value::Undef) => *v = d.clone(),
                _ => return bad(format!("missing a required argument: '{}'", sig.params[i])),
            }
        }
    }
    if sig.vararg {
        out.push(Value::tuple(args[given..].to_vec()));
    }
    if sig.kwarg {
        out.push(Value::dict(extra));
    }
    Ok(out)
}

/// `f(*args, **kw)`.
pub fn call(f: &Value, args: &[Value], kw: Kw) -> R {
    match f {
        Value::Func(f) => {
            let sig = f.sig;
            if kw.is_empty() && args.len() == sig.params.len() && args.len() == sig.positional && !sig.vararg && !sig.kwarg {
                return (f.body)(args);
            }
            (f.body)(&bind(sig, &f.defaults, args, kw)?)
        }
        Value::Builtin(b) => crate::builtins::b(*b, args, kw),
        Value::Bound(b) => crate::methods::method(&b.0, b.1, args, kw),
        Value::Class(c) => {
            let this = Value::Obj(Rc::new(Obj { class: c, fields: RefCell::default() }));
            if c.methods.iter().any(|m| m.0 == "__init__") {
                class_method(&this, c, "__init__", args, kw)?;
            } else if !args.is_empty() || !kw.is_empty() {
                return type_error(format!("{}() takes no arguments", c.name));
            }
            Ok(this)
        }
        v => type_error(format!("'{}' object is not callable", v.type_name())),
    }
}

fn class_method(this: &Value, class: &Class, name: &str, args: &[Value], kw: Kw) -> R {
    let Some((_, sig, body, defaults)) = class.methods.iter().find(|m| m.0 == name) else {
        return Err(Exc::new(Kind::AttributeError, format!("'{}' object has no attribute '{name}'", class.name)));
    };
    let mut all = Vec::with_capacity(args.len() + 1);
    all.push(this.clone());
    all.extend_from_slice(args);
    body(&bind(sig, &defaults()?, &all, kw)?)
}

/// `v.name(*args)` for a value whose methods are not built in.
pub fn call_attr(v: &Value, name: &'static str, args: &[Value], kw: Kw) -> R {
    if let Value::Obj(o) = v {
        let field = o.fields.borrow().iter().find(|f| f.0 == name).map(|f| f.1.clone());
        return match field {
            Some(f) => call(&f, args, kw),
            None => class_method(v, o.class, name, args, kw),
        };
    }
    call(&getattr(v, name)?, args, kw)
}

pub fn getattr(v: &Value, name: &str) -> R {
    let found = match v {
        Value::Module(m) => module_attr(*m, name),
        Value::Obj(o) => {
            let field = o.fields.borrow().iter().find(|f| f.0 == name).map(|f| f.1.clone());
            field.or_else(|| {
                let m = o.class.methods.iter().find(|m| m.0 == name)?;
                Some(Value::Bound(Rc::new((v.clone(), m.0))))
            })
        }
        Value::Func(f) => {
            let own = f.attrs.borrow().iter().find(|a| a.0 == name).map(|a| a.1.clone());
            own.or_else(|| match name {
                "__name__" => Some(f.sig.name.into()),
                "__doc__" => Some(Value::None),
                _ => None,
            })
        }
        Value::Pattern(p) => match name {
            "pattern" => Some(Value::Str(p.source.clone())),
            "flags" => Some(Value::Int(p.program()?.flags as i64 | 32)),
            "groups" => Some(Value::int(p.program()?.groups)),
            _ => None,
        },
        Value::Match(m) => match name {
            "string" => Some(Value::Str(m.text.clone())),
            "re" => Some(Value::Pattern(m.pattern.clone())),
            "lastindex" => {
                let last = (1..m.caps.len() / 2).filter_map(|i| m.span(i).map(|s| (s.1, std::cmp::Reverse(i)))).max();
                Some(last.map_or(Value::None, |x| Value::int(x.1 .0)))
            }
            _ => None,
        },
        Value::Ext(e) => e.getattr(name),
        _ => None,
    };
    if let Some(v) = found {
        return Ok(v);
    }
    match crate::methods::has_method(v, name) {
        Some(name) => Ok(Value::Bound(Rc::new((v.clone(), name)))),
        None => Err(Exc::new(Kind::AttributeError, format!("'{}' object has no attribute '{name}'", v.type_name()))),
    }
}

pub fn setattr(v: &Value, name: &'static str, x: Value) -> R<()> {
    let fields = match v {
        Value::Obj(o) => &o.fields,
        Value::Func(f) => &f.attrs,
        Value::Module(m) => {
            return match slot_of(*m, name) {
                Some(slot) => {
                    gset(slot, x);
                    Ok(())
                }
                None => Err(Exc::new(Kind::AttributeError, name)),
            }
        }
        v => return Err(Exc::new(Kind::AttributeError, format!("'{}' object has no attribute '{name}'", v.type_name()))),
    };
    let mut fields = fields.borrow_mut();
    match fields.iter_mut().find(|f| f.0 == name) {
        Some(f) => f.1 = x,
        None => fields.push((name, x)),
    }
    Ok(())
}

/// A function defined by a `def` or a `lambda`.
pub fn def(sig: &'static Sig, defaults: Vec<Value>, body: impl Fn(&[Value]) -> R + 'static) -> Value {
    Value::Func(Rc::new(Func { sig, defaults, body: Rc::new(body), attrs: RefCell::default() }))
}

/// One module of the bot: its names in the order it first binds them, and its top level.
pub struct Module {
    pub name: &'static str,
    /// The package it sits in; itself for the root.
    pub parent: u16,
    pub package: bool,
    pub names: &'static [(&'static str, u32)],
    pub first_const: u32,
    pub consts: &'static str,
    pub init: fn() -> R<()>,
}

#[derive(Clone, Copy, PartialEq)]
enum State {
    New,
    /// Started; a circular import sees it as it stands.
    Started,
}

thread_local! {
    static MODULES: Cell<&'static [Module]> = const { Cell::new(&[]) };
    static STATES: RefCell<Vec<State>> = const { RefCell::new(Vec::new()) };
    static GLOBALS: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) };
    static CONSTS: RefCell<Vec<Option<&'static Value>>> = const { RefCell::new(Vec::new()) };
}

/// Set up this thread to run a set of modules.
pub fn install(modules: &'static [Module], globals: usize, consts: usize) {
    MODULES.set(modules);
    STATES.set(vec![State::New; modules.len()]);
    GLOBALS.set(vec![Value::Undef; globals]);
    CONSTS.set(vec![None; consts]);
}

/// Read a module-level name.
#[inline]
pub fn g(slot: u32) -> Value {
    GLOBALS.with_borrow(|g| g[slot as usize].clone())
}

/// Read a module-level name that may not be bound yet.
pub fn g_checked(slot: u32, name: &str) -> R {
    match g(slot) {
        Value::Undef => Err(Exc::new(Kind::NameError, format!("name '{name}' is not defined"))),
        v => Ok(v),
    }
}

pub fn gset(slot: u32, v: Value) {
    let old = GLOBALS.with_borrow_mut(|g| std::mem::replace(&mut g[slot as usize], v));
    drop(old);
}

/// A literal from the module's data file.
#[inline]
pub fn k(index: u32) -> &'static Value {
    static MISSING: &str = "a constant was read before its module was loaded";
    CONSTS.with_borrow(|c| c[index as usize]).expect(MISSING)
}

pub fn modules() -> &'static [Module] {
    MODULES.get()
}

pub fn import(m: u16) -> R {
    let module = &modules()[m as usize];
    if STATES.with_borrow(|s| s[m as usize]) == State::New {
        if module.parent != m {
            import(module.parent)?;
        }
        // The package may have imported it on the way.
        if STATES.with_borrow(|s| s[m as usize]) == State::New {
            STATES.with_borrow_mut(|s| s[m as usize] = State::Started);
            load_consts(module);
            if let Err(e) = (module.init)() {
                if std::env::var_os("RUSTBOT_DEBUG").is_some() {
                    eprintln!("import of {} failed: {e}", module.name);
                }
                STATES.with_borrow_mut(|s| s[m as usize] = State::New);
                return Err(e);
            }
        }
    }
    Ok(Value::Module(m))
}

fn load_consts(module: &Module) {
    if CONSTS.with_borrow(|c| c.get(module.first_const as usize).is_none_or(Option::is_some)) {
        return;
    }
    for (at, line) in (module.first_const as usize..).zip(module.consts.lines()) {
        let v = crate::literal::parse(line);
        CONSTS.with_borrow_mut(|c| c[at] = Some(Box::leak(Box::new(v))));
    }
}

fn slot_of(m: u16, name: &str) -> Option<u32> {
    // Names are few per module and looked up rarely: calls between modules are resolved ahead of time.
    modules()[m as usize].names.iter().find(|n| n.0 == name).map(|n| n.1)
}

/// A submodule of a package, by its last name.
pub fn submodule(m: u16, name: &str) -> Option<u16> {
    let all = modules();
    let i =
        all.iter().enumerate().position(|(i, x)| x.parent == m && i != m as usize && x.name.rsplit('.').next() == Some(name))?;
    Some(i as u16)
}

fn module_attr(m: u16, name: &str) -> Option<Value> {
    if name == "__name__" {
        return Some(modules()[m as usize].name.into());
    }
    if let Some(slot) = slot_of(m, name) {
        let v = g(slot);
        if !matches!(v, Value::Undef) {
            return Some(v);
        }
    }
    let sub = submodule(m, name)?;
    (STATES.with_borrow(|s| s[sub as usize]) == State::Started).then_some(Value::Module(sub))
}

/// `from module import name`.
pub fn import_from(m: u16, name: &str) -> R {
    import(m)?;
    if let Some(v) = module_attr(m, name) {
        return Ok(v);
    }
    match submodule(m, name) {
        Some(sub) => import(sub),
        None => Err(Exc::new(Kind::ImportError, format!("cannot import name '{name}'"))),
    }
}

/// `importlib.import_module`, for an absolute name or one relative to `package`.
pub fn import_module(name: &Value, package: &str) -> R {
    let name = crate::ops::to_text(name)?;
    let dots = name.bytes().take_while(|b| *b == b'.').count();
    let mut full = name.to_string();
    if dots > 0 {
        let mut base = package;
        for _ in 1..dots {
            base = base.rsplit_once('.').map_or(base, |x| x.0);
        }
        full = format!("{base}.{}", &name[dots..]);
    }
    match modules().iter().position(|m| m.name == full) {
        Some(m) => import(m as u16),
        None => Err(Exc::new(Kind::ImportError, format!("No module named '{full}'"))),
    }
}

/// The names of a package's modules, sorted, as `pkgutil.iter_modules` gives them.
pub fn iter_modules(package: u16) -> Vec<&'static str> {
    let mut names: Vec<_> = modules()
        .iter()
        .enumerate()
        .filter(|(i, m)| m.parent == package && *i != package as usize)
        .filter_map(|(_, m)| m.name.rsplit('.').next())
        .collect();
    names.sort_unstable();
    names
}

/// `globals()` or `vars(module)`, as a snapshot.
pub fn namespace(m: u16) -> R {
    let mut d = Dict::default();
    for (name, slot) in modules()[m as usize].names {
        let v = g(*slot);
        if !matches!(v, Value::Undef) {
            let k = Value::from(*name);
            d.insert(hash(&k)?, k, v);
        }
    }
    Ok(Value::dict(d))
}

/// `globals()[name] = v`.
pub fn set_global(m: u16, name: &Value, v: Value) -> R<()> {
    match slot_of(m, crate::ops::to_text(name)?) {
        Some(slot) => {
            gset(slot, v);
            Ok(())
        }
        None => Err(Exc::new(Kind::KeyError, repr(name))),
    }
}
