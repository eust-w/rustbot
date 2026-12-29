//! Generated from `bot/knowledge/nursing.py` by tools/py2rs.py.
//!
//! Entry points for a named job, and the other things a line can call points.
//!
//! "how many points do i need for nursing" was answered with "Yes - it is the normal way to feed a
//! baby and it is what the milk is for. Feed on demand ... eight to twelve times in 24 hours." The
//! feeding card keys on "nursing" and on "how many", the driving card keys on "points", and nothing
//! held either of them off a question about UCAS points. The careers card in study.py has the
//! answer - "Nursing wants five GCSEs at grade 4 or above" - but its key asks for the exam words
//! ("what gcses are needed") and a line that says "points" only reached the two cards that are
//! about something else.
//!
//! The row here is the pairing that makes the question: a job or a course, and a points word. It
//! lives in its own domain on purpose. The matcher weighs a key word by how rare it is inside its
//! own domain, so a second row in study.py that lists every career name would make "nursing" common
//! there and quietly change which card two other lines reached. A domain of its own leaves every
//! other card's score exactly as it was.
//!
//! The answer is study.py's own table, so there is one place that knows what nursing asks for.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 230;
const K: u32 = 39744;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 19461;
    pub const G_entry: u32 = 19462;
    pub const G_CAREER_SUBJECTS: u32 = 19463;
    pub const G__career_subjects: u32 = 19464;
    pub const G_ENTRIES: u32 = 19465;
    pub const G__POINT_WORDS: u32 = 19466;
    pub const G__CAREER_NAMES: u32 = 19467;
}


fn init_0() -> R<()> {
    rt::gset(n::G_entry, rt::import_from(crate::knowledge::lookup::ID, "entry")?);
    rt::gset(n::G_CAREER_SUBJECTS, rt::import_from(crate::knowledge::study::ID, "CAREER_SUBJECTS")?);
    rt::gset(n::G__career_subjects, rt::import_from(crate::knowledge::study::ID, "_career_subjects")?);
    rt::gset(n::G_ENTRIES, V::list(vec![]));
    rt::gset(n::G__POINT_WORDS, rt::k(K + 0).clone());
    rt::gset(n::G__CAREER_NAMES, V::tuple({ let mut l1: Vec<V> = Vec::new();
    for x2 in rt::iter(&rt::g_checked(n::G_CAREER_SUBJECTS, "CAREER_SUBJECTS")?)? {
    let u3 = rt::unpack(&x2, 2)?;
    let v_names = u3[0].clone();
    let v__ = u3[1].clone();
    for x4 in rt::iter(&v_names)? {
    let v_name = x4;
    l1.push(v_name.clone());
    }
    }
l1 }));
    let _ = rt::method(&rt::g_checked(n::G_ENTRIES, "ENTRIES")?, "append", &[crate::knowledge::lookup::entry(&[rt::k(K + 1 /* career-entry-points */).clone(), V::tuple(vec![rt::g_checked(n::G__CAREER_NAMES, "_CAREER_NAMES")?, rt::g_checked(n::G__POINT_WORDS, "_POINT_WORDS")?]), rt::g(crate::knowledge::study::n::G__career_subjects), rt::k(K + 2).clone(), V::Int(6), rt::default(crate::knowledge::lookup::n::G_entry, 5), rt::default(crate::knowledge::lookup::n::G_entry, 6), V::Bool(false), V::Bool(false), V::None, rt::default(crate::knowledge::lookup::n::G_entry, 10), V::Bool(false), rt::default(crate::knowledge::lookup::n::G_entry, 12), rt::default(crate::knowledge::lookup::n::G_entry, 13)])?], &[])?;
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
