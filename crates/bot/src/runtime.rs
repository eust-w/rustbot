//! The turn loop: every module may propose a reply and the arbiter picks one.
//!
//! A module that fails is skipped, and a turn never fails.

use std::collections::HashMap;

use pyrt::builtins::{self, callable, deepcopy};
use pyrt::call::{call, getattr, import, install, iter_modules, submodule};
use pyrt::ops;
use pyrt::rt::V;
use pyrt::set::Dict;
use pyrt::value::{eq, hash, is, R};

use crate::table::{CONSTS, GLOBALS, MODULES};

const FALLBACK: &str = "Hello!";

/// One module's hook, with the module's name and priority.
struct Hook {
    name: &'static str,
    priority: V,
    call: V,
}

/// One proposed reply.
pub struct Candidate {
    pub module: &'static str,
    pub priority: V,
    pub reply: String,
}

/// What a turn came to.
pub struct Turn {
    pub reply: String,
    pub module: Option<&'static str>,
    pub candidates: Vec<Candidate>,
}

/// The loaded bot. Values are shared by reference count, so it stays on the thread that made it.
pub struct Bot {
    observers: Vec<Hook>,
    handlers: Vec<Hook>,
    after: Vec<Hook>,
    arbiter: Option<V>,
}

/// One conversation's memory.
pub struct Memory(V);

impl Default for Memory {
    fn default() -> Memory {
        Memory(V::dict(Dict::default()))
    }
}

impl Memory {
    /// The memory as Python would print it, for comparing with the original.
    pub fn repr(&self) -> String {
        pyrt::value::repr(&self.0)
    }

    /// The user's name, if they have given it.
    pub fn name(&self) -> Option<String> {
        match entry(&entry(&self.0, "user")?, "name")? {
            V::Str(name) if !name.is_empty() => Some(name.to_string()),
            _ => None,
        }
    }

    /// Take over a name given elsewhere, unless there is one already.
    pub fn suggest_name(&mut self, name: &str) {
        let (V::Dict(memory), user) = (&self.0, entry(&self.0, "user")) else { return };
        let insert = |d: &mut Dict, key: &str, value: V| {
            let key = V::from(key);
            d.insert(hash(&key).unwrap_or(0), key, value);
        };
        match user {
            None => insert(&mut memory.borrow_mut(), "user", record(&[("name", name.into())])),
            Some(V::Dict(user)) if entry(&V::Dict(user.clone()), "name").is_none() => insert(&mut user.borrow_mut(), "name", name.into()),
            Some(_) => {}
        }
    }
}

fn entry(dict: &V, key: &str) -> Option<V> {
    let V::Dict(d) = dict else { return None };
    let key = V::from(key);
    let found = d.borrow().get(hash(&key).ok()?, &key).cloned();
    found
}

fn debug(what: &str, name: &str, e: &pyrt::value::Exc) {
    if std::env::var_os("RUSTBOT_DEBUG").is_some() {
        eprintln!("{what} in {name} failed: {e}");
    }
}

/// Fix the choice of wording, as `random.seed(n)`.
pub fn seed(n: i64) {
    builtins::seed(n);
}

impl Bot {
    /// Load every module, highest `PRIORITY` first and then by name.
    pub fn load() -> Bot {
        install(MODULES, GLOBALS, CONSTS);
        let package = crate::modules::ID;
        // A package that cannot be imported leaves no modules, and every turn gets the fallback.
        let _ = import(package);
        let mut loaded: Vec<(V, &'static str, V)> = Vec::new();
        for name in iter_modules(package) {
            let Some(module) = submodule(package, name).and_then(|m| import(m).ok()) else {
                continue;
            };
            let priority = match getattr(&module, "PRIORITY") {
                Ok(p @ (V::Int(_) | V::Float(_))) => p,
                _ => V::Int(0),
            };
            loaded.push((priority, name, module));
        }
        // Stable, and the names arrive sorted.
        loaded.sort_by(|a, b| b.0.as_float().partial_cmp(&a.0.as_float()).unwrap_or(std::cmp::Ordering::Equal));
        let hooks = |hook: &str| {
            let found = loaded.iter().filter_map(|(priority, name, module)| {
                let f = getattr(module, hook).ok().filter(callable)?;
                Some(Hook { name, priority: priority.clone(), call: f })
            });
            found.collect::<Vec<_>>()
        };
        let arbiter = loaded.iter().find(|m| m.1 == "arbiter").and_then(|m| getattr(&m.2, "choose").ok());
        Bot { observers: hooks("observe"), handlers: hooks("respond"), after: hooks("after"), arbiter }
    }

    /// The arbiter's pick; the first candidate when it fails or returns nonsense.
    fn choose(&self, text: &V, memory: &V, candidates: &[Candidate]) -> usize {
        let Some(arbiter) = self.arbiter.as_ref().filter(|_| candidates.len() > 1) else {
            return 0;
        };
        let views: Vec<V> = candidates
            .iter()
            .map(|c| record(&[("module", c.module.into()), ("priority", c.priority.clone()), ("reply", c.reply.as_str().into())]))
            .collect();
        let picked = match call(arbiter, &[text.clone(), memory.clone(), V::list(views.clone())], &[]) {
            Ok(v) => v,
            Err(e) => {
                debug("choose", "arbiter", &e);
                return 0;
            }
        };
        match &picked {
            V::Int(i) if (0..views.len() as i64).contains(i) => *i as usize,
            V::Dict(_) => {
                let module = |v: &V| ops::index(v, &"module".into()).unwrap_or(V::None);
                let same = |view: &V| is(view, &picked) || eq(&module(view), &module(&picked));
                views.iter().position(same).unwrap_or(0)
            }
            _ => 0,
        }
    }

    /// One turn. Updates the memory in place.
    pub fn turn(&self, text: &str, memory: &mut Memory) -> Turn {
        let text = V::from(text);
        let memory = &memory.0;
        for hook in &self.observers {
            if let Err(e) = call(&hook.call, &[text.clone(), memory.clone()], &[]) {
                debug("observe", hook.name, &e);
            }
        }
        let (mut candidates, mut copies) = (Vec::new(), Vec::new());
        for hook in &self.handlers {
            let mine = copy(memory).unwrap_or_else(|_| memory.clone());
            match call(&hook.call, &[text.clone(), mine.clone()], &[]) {
                Ok(V::Str(reply)) if !reply.trim_matches(pyrt::text::is_space).is_empty() => {
                    candidates.push(Candidate { module: hook.name, priority: hook.priority.clone(), reply: reply.to_string() });
                    copies.push(mine);
                }
                Ok(_) => {}
                Err(e) => debug("respond", hook.name, &e),
            }
        }
        let (mut reply, mut module) = (FALLBACK.to_string(), None);
        if !candidates.is_empty() {
            let index = self.choose(&text, memory, &candidates);
            reply.clone_from(&candidates[index].reply);
            module = Some(candidates[index].module);
            if !is(&copies[index], memory) {
                if let (V::Dict(kept), V::Dict(chosen)) = (memory, &copies[index]) {
                    let chosen = chosen.borrow().clone();
                    let old = kept.replace(chosen);
                    drop(old);
                }
            }
        }
        for hook in &self.after {
            if let Err(e) = call(&hook.call, &[text.clone(), reply.as_str().into(), memory.clone()], &[]) {
                debug("after", hook.name, &e);
            }
        }
        let said = record(&[("user", text), ("bot", reply.as_str().into()), ("module", module.map_or(V::None, V::from))]);
        remember(memory, said);
        Turn { reply, module, candidates }
    }
}

fn record(fields: &[(&str, V)]) -> V {
    let mut d = Dict::default();
    for (k, v) in fields {
        let k = V::from(*k);
        d.insert(hash(&k).unwrap_or(0), k, v.clone());
    }
    V::dict(d)
}

/// A module's own copy of memory. `turns` is shared: only the runtime writes it.
fn copy(memory: &V) -> R {
    let V::Dict(d) = memory else {
        return Ok(memory.clone());
    };
    let mut out = Dict::default();
    for (h, k, v) in d.borrow().hashed() {
        let v = if ops::eq_str(k, "turns") { v.clone() } else { deepcopy(v, &mut HashMap::new())? };
        out.insert(h, k.clone(), v);
    }
    Ok(V::dict(out))
}

fn remember(memory: &V, said: V) {
    let V::Dict(d) = memory else { return };
    let key = V::from("turns");
    let h = hash(&key).unwrap_or(0);
    let turns = match d.borrow().get(h, &key) {
        Some(V::List(l)) => Some(l.clone()),
        _ => None,
    };
    match turns {
        Some(l) => l.borrow_mut().push(said),
        None => {
            d.borrow_mut().insert(h, key, V::list(vec![said]));
        }
    }
}
