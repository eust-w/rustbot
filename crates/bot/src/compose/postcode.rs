//! Generated from `bot/compose/postcode.py` by tools/py2rs.py.
//!
//! A fact that belongs to the person's address, which only a postcode can answer.
//!
//! The fallback cannot see where the person lives, but every such fact has one official lookup
//! that needs nothing else: theyworkforyou for the MP, the MSP, the MS and the MLA, the council
//! for the ward and the polling station, the bill for the supplier, gov.uk for the flood map, the
//! council tax band and the EPC, Ofcom for the line, the council for the road, the catchment and
//! the smoke control area, the heritage list for a listed building, the water company for the
//! hardness, UKradon for the radon chance, and 105 for a power cut. This module reads the ask and
//! hands back the honest limit plus that lookup; it never guesses a fact.

use pyrt::rt::{self, B, R, V};

pub const ID: u16 = 77;
const K: u32 = 6762;

/// Where this module keeps its names.
pub mod n {
    pub const G_re: u32 = 8300;
    pub const G_POSTCODE_LOOKUPS: u32 = 8301;
    pub const G_POSTCODE_NOT: u32 = 8302;
    pub const G_a_postcode_lookup: u32 = 8303;
}


/// The honest line for a fact that only the person's postcode can answer, or None.
pub fn a_postcode_lookup(a: &[V]) -> R {
    let _depth = rt::enter()?;
    let mut v_clean = a[0].clone();
    let mut v__name = V::Undef;
    let mut v_pattern = V::Undef;
    let mut v_options = V::Undef;
    if rt::truthy(&rt::method(&rt::g(n::G_POSTCODE_NOT), "search", &[v_clean.clone()], &[])?) {
        return Ok(V::None);
    }
    'l2: for x1 in rt::iter(&rt::g(n::G_POSTCODE_LOOKUPS))? {
        let w3 = x1;
        let u3 = rt::unpack(&w3, 3)?;
        v__name = u3[0].clone();
        v_pattern = u3[1].clone();
        v_options = u3[2].clone();
        if rt::truthy(&rt::method(&v_pattern, "search", &[v_clean.clone()], &[])?) {
            return Ok(v_options.clone());
        }
    }
    return Ok(V::None);
}
static SIG_a_postcode_lookup: rt::Sig = rt::Sig { name: "a_postcode_lookup", params: &["clean"], positional: 1, vararg: false, kwarg: false };

fn init_0() -> R<()> {
    rt::gset(n::G_POSTCODE_LOOKUPS, V::tuple(vec![V::tuple(vec![rt::k(K + 0 /* representative */).clone(), rt::pattern(rt::k(K + 1), &V::Int(0))?, rt::k(K + 2).clone()]), V::tuple(vec![rt::k(K + 3 /* assembly */).clone(), rt::pattern(rt::k(K + 4), &V::Int(0))?, rt::k(K + 5).clone()]), V::tuple(vec![rt::k(K + 6 /* water hardness */).clone(), rt::pattern(rt::k(K + 7), &V::Int(0))?, rt::k(K + 8).clone()]), V::tuple(vec![rt::k(K + 9 /* radon */).clone(), rt::pattern(rt::k(K + 10), &V::Int(0))?, rt::k(K + 11).clone()]), V::tuple(vec![rt::k(K + 12 /* smoke control */).clone(), rt::pattern(rt::k(K + 13), &V::Int(0))?, rt::k(K + 14).clone()]), V::tuple(vec![rt::k(K + 15 /* power cut */).clone(), rt::pattern(rt::k(K + 16), &V::Int(0))?, rt::k(K + 17).clone()]), V::tuple(vec![rt::k(K + 18 /* mp */).clone(), rt::pattern(rt::k(K + 19), &V::Int(0))?, rt::k(K + 20).clone()]), V::tuple(vec![rt::k(K + 21 /* councillor */).clone(), rt::pattern(rt::k(K + 22), &V::Int(0))?, rt::k(K + 23).clone()]), V::tuple(vec![rt::k(K + 24 /* poll card */).clone(), rt::pattern(rt::k(K + 25), &V::Int(0))?, rt::k(K + 26).clone()]), V::tuple(vec![rt::k(K + 27 /* polling */).clone(), rt::pattern(rt::k(K + 28), &V::Int(0))?, rt::k(K + 29).clone()]), V::tuple(vec![rt::k(K + 30 /* council area */).clone(), rt::pattern(rt::k(K + 31), &V::Int(0))?, rt::k(K + 32).clone()]), V::tuple(vec![rt::k(K + 33 /* water */).clone(), rt::pattern(rt::k(K + 34), &V::Int(0))?, rt::k(K + 35).clone()]), V::tuple(vec![rt::k(K + 36 /* energy */).clone(), rt::pattern(rt::k(K + 37), &V::Int(0))?, rt::k(K + 38).clone()]), V::tuple(vec![rt::k(K + 39 /* flood risk */).clone(), rt::pattern(rt::k(K + 40), &V::Int(0))?, rt::k(K + 41).clone()]), V::tuple(vec![rt::k(K + 42 /* broadband */).clone(), rt::pattern(rt::k(K + 43), &V::Int(0))?, rt::k(K + 44).clone()]), V::tuple(vec![rt::k(K + 45 /* mobile coverage */).clone(), rt::pattern(rt::k(K + 46), &V::Int(0))?, rt::k(K + 47).clone()]), V::tuple(vec![rt::k(K + 48 /* bin day */).clone(), rt::pattern(rt::k(K + 49), &V::Int(0))?, rt::k(K + 50).clone()]), V::tuple(vec![rt::k(K + 51 /* epc */).clone(), rt::pattern(rt::k(K + 52), &V::Int(0))?, rt::k(K + 53).clone()]), V::tuple(vec![rt::k(K + 54 /* listed */).clone(), rt::pattern(rt::k(K + 55), &V::Int(0))?, rt::k(K + 56).clone()]), V::tuple(vec![rt::k(K + 57 /* roads */).clone(), rt::pattern(rt::k(K + 58), &V::Int(0))?, rt::k(K + 59).clone()]), V::tuple(vec![rt::k(K + 60 /* clean air zone */).clone(), rt::pattern(rt::k(K + 61), &V::Int(0))?, rt::k(K + 62).clone()]), V::tuple(vec![rt::k(K + 63 /* council tax band */).clone(), rt::pattern(rt::k(K + 64), &V::Int(0))?, rt::k(K + 65).clone()]), V::tuple(vec![rt::k(K + 66 /* school catchment */).clone(), rt::pattern(rt::k(K + 67), &V::Int(0))?, rt::k(K + 68).clone()]), V::tuple(vec![rt::k(K + 69 /* school term dates */).clone(), rt::pattern(rt::k(K + 70), &V::Int(0))?, rt::k(K + 71).clone()])]));
    rt::gset(n::G_POSTCODE_NOT, rt::pattern(rt::k(K + 72), &V::Int(0))?);
    rt::gset(n::G_a_postcode_lookup, rt::def(&SIG_a_postcode_lookup, vec![], self::a_postcode_lookup));
    Ok(())
}

/// The module's top level.
pub fn init() -> R<()> {
    init_0()?;
    Ok(())
}
