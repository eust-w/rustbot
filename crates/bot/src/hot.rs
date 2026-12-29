//! Hand-written versions of the few functions most of a turn is spent in. `tools/py2rs.py` calls
//! them from the generated ones (see `OVERRIDES` there); each has to answer just as the original.

use std::cell::{OnceCell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use pyrt::rt::{self, B, R, V};

use crate::knowledge::lookup::_forms;

/// A word and its loose forms, which depend on nothing but the word.
struct Word(V, OnceCell<V>);

impl Word {
    fn meets(&self, want: &V) -> R<bool> {
        if self.1.get().is_none() {
            let _ = self.1.set(_forms(std::slice::from_ref(&self.0))?);
        }
        Ok(match (self.1.get(), want) {
            (Some(V::Frozen(forms)), V::Frozen(want)) => forms.meets(want),
            _ => false,
        })
    }
}

/// Every phrase of an entry's key, in lower case and split into words.
type Phrases = Rc<Vec<Vec<Word>>>;

thread_local! {
    /// By the address of the key, which is held here so that the address stays its own.
    static PHRASES: RefCell<HashMap<usize, (V, Phrases)>> = RefCell::default();
}

fn phrases(key: &V) -> R<Phrases> {
    let address = match key {
        V::Tuple(t) => Rc::as_ptr(t) as usize,
        _ => 0,
    };
    if let Some(found) = PHRASES.with_borrow(|p| p.get(&address).map(|x| x.1.clone())) {
        return Ok(found);
    }
    let mut out = Vec::new();
    for part in rt::iter(key)? {
        let part = if rt::isa(&part, &[B::tuple]) { part } else { V::tuple(vec![part]) };
        for alternative in rt::iter(&part)?.filter(|a| rt::isa(a, &[B::str])) {
            out.push(rt::iter(&rt::split(&rt::lower(&alternative)?)?)?.map(|w| Word(w, OnceCell::new())).collect());
        }
    }
    let out = Rc::new(out);
    if address != 0 {
        PHRASES.with_borrow_mut(|p| p.insert(address, (key.clone(), out.clone())));
    }
    Ok(out)
}

/// `lookup._the_key_names_the_thing`, with each key split once. Every entry of the knowledge base
/// comes through here, several times a turn.
pub fn the_key_names_the_thing(item: &V, thing: &V) -> R {
    let mut wanted = Vec::new();
    for word in rt::iter(thing)? {
        wanted.push(_forms(&[word])?);
    }
    'phrase: for words in phrases(&rt::getattr(item, "key")?)?.iter().filter(|w| w.len() == wanted.len()) {
        for (word, want) in words.iter().zip(&wanted) {
            if !word.meets(want)? {
                continue 'phrase;
            }
        }
        return Ok(V::Bool(true));
    }
    Ok(V::Bool(false))
}

/// `lookup._key_names`: whether any word of the entry's key is one of the frame words.
pub fn key_names(frame_words: &V, item: &V) -> R {
    for word in phrases(&rt::getattr(item, "key")?)?.iter().flatten() {
        if rt::contains(frame_words, &word.0)? {
            return Ok(V::Bool(true));
        }
    }
    Ok(V::Bool(false))
}
