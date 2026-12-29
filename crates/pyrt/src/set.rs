//! `set` and `dict` with CPython's iteration order.
//!
//! The bot iterates sets in places where the order reaches a reply, so `Set` reproduces the table
//! layout of CPython 3.9's `setobject.c`: the same probes, the same growth, the same merges.

use crate::value::{eq, Value};

const LINEAR_PROBES: usize = 9;

#[derive(Clone)]
enum Slot {
    Empty,
    Dummy,
    Full(i64, Value),
}

#[derive(Clone)]
pub struct Set {
    table: Vec<Slot>,
    fill: usize,
    used: usize,
    finger: usize,
}

impl Default for Set {
    fn default() -> Set {
        Set { table: vec![Slot::Empty; 8], fill: 0, used: 0, finger: 0 }
    }
}

impl Set {
    pub fn len(&self) -> usize {
        self.used
    }

    pub fn is_empty(&self) -> bool {
        self.used == 0
    }

    fn mask(&self) -> usize {
        self.table.len() - 1
    }

    /// The slot holding the key, or the first free slot on its probe path.
    fn find(&self, hash: i64, key: &Value) -> Result<usize, usize> {
        let mask = self.mask();
        let mut perturb = hash as u64;
        let mut i = hash as usize & mask;
        loop {
            let last = if i + LINEAR_PROBES <= mask { i + LINEAR_PROBES } else { i };
            for j in i..=last {
                match &self.table[j] {
                    Slot::Empty => return Err(j),
                    Slot::Full(h, k) if *h == hash && eq(k, key) => return Ok(j),
                    _ => {}
                }
            }
            perturb >>= 5;
            i = i.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb as usize) & mask;
        }
    }

    pub fn contains(&self, hash: i64, key: &Value) -> bool {
        self.used > 0 && self.find(hash, key).is_ok()
    }

    pub fn add(&mut self, hash: i64, key: Value) -> bool {
        match self.find(hash, &key) {
            Ok(_) => false,
            Err(at) => {
                self.table[at] = Slot::Full(hash, key);
                self.fill += 1;
                self.used += 1;
                if self.fill * 5 >= self.mask() * 3 {
                    self.resize(if self.used > 50000 { self.used * 2 } else { self.used * 4 });
                }
                true
            }
        }
    }

    fn insert_clean(&mut self, hash: i64, key: Value) {
        let mask = self.mask();
        let mut perturb = hash as u64;
        let mut i = hash as usize & mask;
        loop {
            let last = if i + LINEAR_PROBES <= mask { i + LINEAR_PROBES } else { i };
            for j in i..=last {
                if matches!(self.table[j], Slot::Empty) {
                    self.table[j] = Slot::Full(hash, key);
                    return;
                }
            }
            perturb >>= 5;
            i = i.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb as usize) & mask;
        }
    }

    fn resize(&mut self, want: usize) {
        let mut size = 8;
        while size <= want {
            size <<= 1;
        }
        let old = std::mem::replace(&mut self.table, vec![Slot::Empty; size]);
        self.fill = self.used;
        for slot in old {
            if let Slot::Full(h, k) = slot {
                self.insert_clean(h, k);
            }
        }
    }

    /// Make room the way a `dict` or a set of `extra` keys being merged in does.
    pub fn reserve(&mut self, extra: usize) {
        if (self.fill + extra) * 5 >= self.mask() * 3 {
            self.resize((self.used + extra) * 2);
        }
    }

    /// `self |= other` for another set.
    pub fn merge(&mut self, other: &Set) {
        if other.used == 0 {
            return;
        }
        self.reserve(other.used);
        if self.fill == 0 {
            if self.table.len() == other.table.len() && other.fill == other.used {
                self.table.clone_from(&other.table);
            } else {
                for (h, k) in other.entries() {
                    self.insert_clean(h, k.clone());
                }
            }
            self.fill = other.used;
            self.used = other.used;
            return;
        }
        for (h, k) in other.entries() {
            self.add(h, k.clone());
        }
    }

    pub fn entries(&self) -> impl Iterator<Item = (i64, &Value)> {
        self.table.iter().filter_map(|slot| match slot {
            Slot::Full(h, k) => Some((*h, k)),
            _ => None,
        })
    }

    pub fn iter(&self) -> impl Iterator<Item = &Value> {
        self.entries().map(|(_, k)| k)
    }

    /// The next key at or after table position `at`, and where to go on from.
    pub fn next_from(&self, mut at: usize) -> Option<(usize, Value)> {
        while at < self.table.len() {
            if let Slot::Full(_, k) = &self.table[at] {
                return Some((at + 1, k.clone()));
            }
            at += 1;
        }
        None
    }

    pub fn discard(&mut self, hash: i64, key: &Value) -> bool {
        match self.find(hash, key) {
            Ok(at) => {
                self.table[at] = Slot::Dummy;
                self.used -= 1;
                true
            }
            Err(_) => false,
        }
    }

    pub fn pop(&mut self) -> Option<Value> {
        if self.used == 0 {
            return None;
        }
        let mask = self.mask();
        let mut at = self.finger & mask;
        loop {
            if matches!(self.table[at], Slot::Full(..)) {
                if let Slot::Full(_, k) = std::mem::replace(&mut self.table[at], Slot::Dummy) {
                    self.used -= 1;
                    self.finger = at + 1;
                    return Some(k);
                }
            }
            at = (at + 1) & mask;
        }
    }

    pub fn copy(&self) -> Set {
        let mut out = Set::default();
        out.merge(self);
        out
    }

    pub fn intersection(&self, other: &Set) -> Set {
        let (big, small) = if other.used > self.used { (other, self) } else { (self, other) };
        let mut out = Set::default();
        for (h, k) in small.entries() {
            if big.contains(h, k) {
                out.add(h, k.clone());
            }
        }
        out
    }

    /// Whether anything is in both: `bool(self & other)`.
    pub fn meets(&self, other: &Set) -> bool {
        let (big, small) = if other.used > self.used { (other, self) } else { (self, other) };
        small.entries().any(|(h, k)| big.contains(h, k))
    }

    pub fn difference(&self, other: &Set) -> Set {
        if self.used >> 2 > other.used {
            let mut out = self.copy();
            for (h, k) in other.entries() {
                out.discard(h, k);
            }
            out.shake_out();
            return out;
        }
        let mut out = Set::default();
        for (h, k) in self.entries() {
            if !other.contains(h, k) {
                out.add(h, k.clone());
            }
        }
        out
    }

    /// Drop the dummies left by many removals, as `difference_update` does at its end.
    pub fn shake_out(&mut self) {
        if self.fill - self.used > self.mask() / 4 {
            self.resize(if self.used > 50000 { self.used * 2 } else { self.used * 4 });
        }
    }

    pub fn symmetric_difference(&self, other: &Set) -> Set {
        let mut out = other.copy();
        for (h, k) in self.entries() {
            if !out.discard(h, k) {
                out.add(h, k.clone());
            }
        }
        out
    }

    pub fn is_subset(&self, other: &Set) -> bool {
        self.used <= other.used && self.entries().all(|(h, k)| other.contains(h, k))
    }

    /// The hash of the set as a `frozenset`.
    pub fn hash(&self) -> i64 {
        let mut hash = 0u64;
        for (h, _) in self.entries() {
            let h = h as u64;
            hash ^= ((h ^ 89869747) ^ (h << 16)).wrapping_mul(3644798167);
        }
        hash ^= (self.used as u64 + 1).wrapping_mul(1927868237);
        hash ^= (hash >> 11) ^ (hash >> 25);
        hash = hash.wrapping_mul(69069).wrapping_add(907133923);
        if hash == u64::MAX {
            590923713
        } else {
            hash as i64
        }
    }
}

const FREE: u32 = u32::MAX;
const GONE: u32 = u32::MAX - 1;

/// An insertion-ordered hash map.
#[derive(Clone, Default)]
pub struct Dict {
    entries: Vec<Option<(i64, Value, Value)>>,
    index: Vec<u32>,
    used: usize,
    /// Index slots that are not free, live or gone.
    filled: usize,
}

impl Dict {
    pub fn len(&self) -> usize {
        self.used
    }

    pub fn is_empty(&self) -> bool {
        self.used == 0
    }

    /// (index slot, entry) of a key. Small dicts have no index and are scanned.
    fn find(&self, hash: i64, key: &Value) -> Option<(usize, usize)> {
        if self.index.is_empty() {
            return self.entries.iter().position(|e| matches!(e, Some((h, k, _)) if *h == hash && eq(k, key))).map(|i| (0, i));
        }
        let mask = self.index.len() - 1;
        let mut at = (hash as u64).wrapping_mul(0x9e3779b97f4a7c15) as usize >> 20 & mask;
        loop {
            match self.index[at] {
                FREE => return None,
                GONE => {}
                i => {
                    if let Some((h, k, _)) = &self.entries[i as usize] {
                        if *h == hash && eq(k, key) {
                            return Some((at, i as usize));
                        }
                    }
                }
            }
            at = (at + 1) & mask;
        }
    }

    pub fn get(&self, hash: i64, key: &Value) -> Option<&Value> {
        let (_, i) = self.find(hash, key)?;
        self.entries[i].as_ref().map(|e| &e.2)
    }

    pub fn insert(&mut self, hash: i64, key: Value, value: Value) -> Option<Value> {
        if let Some((_, i)) = self.find(hash, &key) {
            return self.entries[i].as_mut().map(|e| std::mem::replace(&mut e.2, value));
        }
        self.entries.push(Some((hash, key, value)));
        self.used += 1;
        if self.index.is_empty() {
            if self.entries.len() > 8 {
                self.rebuild();
            }
        } else if (self.filled + 1) * 3 > self.index.len() * 2 {
            self.rebuild();
        } else {
            self.link(self.entries.len() - 1, hash);
        }
        None
    }

    fn link(&mut self, entry: usize, hash: i64) {
        let mask = self.index.len() - 1;
        let mut at = (hash as u64).wrapping_mul(0x9e3779b97f4a7c15) as usize >> 20 & mask;
        while self.index[at] != FREE {
            at = (at + 1) & mask;
        }
        self.index[at] = entry as u32;
        self.filled += 1;
    }

    fn rebuild(&mut self) {
        self.entries.retain(Option::is_some);
        self.index.clear();
        self.filled = 0;
        if self.entries.len() > 8 {
            self.index.resize((self.entries.len() * 3).next_power_of_two(), FREE);
            for i in 0..self.entries.len() {
                if let Some(hash) = self.entries[i].as_ref().map(|e| e.0) {
                    self.link(i, hash);
                }
            }
        }
    }

    pub fn remove(&mut self, hash: i64, key: &Value) -> Option<Value> {
        let (slot, i) = self.find(hash, key)?;
        if !self.index.is_empty() {
            self.index[slot] = GONE;
        }
        self.used -= 1;
        self.entries[i].take().map(|e| e.2)
    }

    pub fn pop_last(&mut self) -> Option<(Value, Value)> {
        let (h, k) = self.entries.iter().rev().flatten().next().map(|e| (e.0, e.1.clone()))?;
        self.remove(h, &k).map(|v| (k, v))
    }

    pub fn clear(&mut self) {
        *self = Dict::default();
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (&Value, &Value)> {
        self.entries.iter().flatten().map(|e| (&e.1, &e.2))
    }

    pub fn hashed(&self) -> impl Iterator<Item = (i64, &Value, &Value)> {
        self.entries.iter().flatten().map(|e| (e.0, &e.1, &e.2))
    }

    /// The entry at or after position `at`, and where to go on from.
    pub fn next_from(&self, mut at: usize) -> Option<(usize, Value, Value)> {
        while at < self.entries.len() {
            if let Some((_, k, v)) = &self.entries[at] {
                return Some((at + 1, k.clone(), v.clone()));
            }
            at += 1;
        }
        None
    }
}
