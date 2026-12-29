//! Python's `str`: immutable, indexed by code point, with a cached hash.

use std::cell::{Cell, OnceCell};
use std::ops::Deref;
use std::rc::Rc;

struct Inner {
    text: Box<str>,
    ascii: bool,
    chars: OnceCell<Box<[char]>>,
    hash: Cell<Option<i64>>,
}

#[derive(Clone)]
pub struct Str(Rc<Inner>);

impl Deref for Str {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0.text
    }
}

impl From<String> for Str {
    fn from(s: String) -> Str {
        let ascii = s.is_ascii();
        Str(Rc::new(Inner { text: s.into_boxed_str(), ascii, chars: OnceCell::new(), hash: Cell::new(None) }))
    }
}

impl From<&str> for Str {
    fn from(s: &str) -> Str {
        Str::from(s.to_owned())
    }
}

impl PartialEq for Str {
    fn eq(&self, other: &Str) -> bool {
        Rc::ptr_eq(&self.0, &other.0) || self.0.text == other.0.text
    }
}

impl Str {
    pub fn is_ascii(&self) -> bool {
        self.0.ascii
    }

    pub fn addr(&self) -> usize {
        Rc::as_ptr(&self.0) as *const u8 as usize
    }

    /// The code points, decoded once for text that is not ASCII.
    pub fn chars_slice(&self) -> &[char] {
        self.0.chars.get_or_init(|| self.0.text.chars().collect())
    }

    /// Length in code points.
    pub fn count(&self) -> usize {
        if self.0.ascii {
            self.0.text.len()
        } else {
            self.chars_slice().len()
        }
    }

    pub fn char_at(&self, i: usize) -> char {
        if self.0.ascii {
            self.0.text.as_bytes()[i] as char
        } else {
            self.chars_slice()[i]
        }
    }

    /// The text between two code-point offsets, both already inside the string.
    pub fn slice(&self, a: usize, b: usize) -> Str {
        if a >= b {
            return Str::from("");
        }
        if a == 0 && b == self.count() {
            return self.clone();
        }
        if self.0.ascii {
            Str::from(&self.0.text[a..b])
        } else {
            Str::from(self.chars_slice()[a..b].iter().collect::<String>())
        }
    }

    /// A byte offset in the UTF-8 text as a code-point offset.
    pub fn to_index(&self, byte: usize) -> usize {
        if self.0.ascii {
            byte
        } else {
            self.0.text[..byte].chars().count()
        }
    }

    pub fn hash(&self) -> i64 {
        if let Some(h) = self.0.hash.get() {
            return h;
        }
        let h = str_hash(self);
        self.0.hash.set(Some(h));
        h
    }
}

/// CPython's hash (3.11 on) of a `str` under `PYTHONHASHSEED=0`, over its internal representation.
fn str_hash(s: &Str) -> i64 {
    if s.is_empty() {
        return 0;
    }
    let h = if s.is_ascii() {
        siphash13(s.as_bytes())
    } else {
        let chars = s.chars_slice();
        let top = chars.iter().map(|c| *c as u32).max().unwrap_or(0);
        let mut bytes = Vec::with_capacity(chars.len() * 4);
        for c in chars {
            let b = (*c as u32).to_le_bytes();
            let n = if top < 256 {
                1
            } else if top < 65536 {
                2
            } else {
                4
            };
            bytes.extend_from_slice(&b[..n]);
        }
        siphash13(&bytes)
    } as i64;
    if h == -1 {
        -2
    } else {
        h
    }
}

/// SipHash-1-3 with an all-zero key.
fn siphash13(data: &[u8]) -> u64 {
    let mut v = [0x736f6d6570736575u64, 0x646f72616e646f6d, 0x6c7967656e657261, 0x7465646279746573];
    fn round(v: &mut [u64; 4]) {
        v[0] = v[0].wrapping_add(v[1]);
        v[1] = v[1].rotate_left(13) ^ v[0];
        v[0] = v[0].rotate_left(32);
        v[2] = v[2].wrapping_add(v[3]);
        v[3] = v[3].rotate_left(16) ^ v[2];
        v[0] = v[0].wrapping_add(v[3]);
        v[3] = v[3].rotate_left(21) ^ v[0];
        v[2] = v[2].wrapping_add(v[1]);
        v[1] = v[1].rotate_left(17) ^ v[2];
        v[2] = v[2].rotate_left(32);
    }
    let mut words = data.chunks_exact(8);
    for w in &mut words {
        let m = u64::from_le_bytes([w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]]);
        v[3] ^= m;
        round(&mut v);
        v[0] ^= m;
    }
    let mut last = (data.len() as u64) << 56;
    for (i, b) in words.remainder().iter().enumerate() {
        last |= (*b as u64) << (8 * i);
    }
    v[3] ^= last;
    round(&mut v);
    v[0] ^= last;
    v[2] ^= 0xff;
    for _ in 0..3 {
        round(&mut v);
    }
    v[0] ^ v[1] ^ v[2] ^ v[3]
}

/// The value of a decimal digit in any script, as `str.isdigit`'s digits that `int()` accepts.
pub fn decimal_value(c: char) -> Option<u32> {
    if c.is_ascii_digit() {
        return Some(c as u32 - 48);
    }
    // The starts of the ten-digit runs people can plausibly type.
    const STARTS: [u32; 22] = [
        0x660, 0x6f0, 0x7c0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66, 0xe50, 0xed0, 0xf20, 0x1040, 0x17e0,
        0x1810, 0xff10, 0x1d7ce, 0x1d7d8, 0x1d7e2,
    ];
    let c = c as u32;
    STARTS.iter().find(|s| (**s..**s + 10).contains(&c)).map(|s| c - s)
}

/// `str.isspace` for one character.
pub fn is_space(c: char) -> bool {
    crate::regex::is_space(c as u32)
}
