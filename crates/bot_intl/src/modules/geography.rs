//! Countries, their capitals and where they are.

use rules::re::Caps;
use rules::runtime::{Replies, Reply, Turn};

use crate::pack::{Country, Pack};
use crate::text::sentence;

/// The country or capital in the line. Of two at once, such as Guinea in Equatorial Guinea, the longer.
fn find<'a>(pack: &'a Pack, text: &str, capital: bool) -> Option<(&'a Country, Caps)> {
    let found = pack.countries.iter().filter_map(|c| Some((c, if capital { &c.capital_re } else { &c.name_re }.search(text)?)));
    found.max_by_key(|(_, m)| m.end - m.start)
}

pub fn respond(pack: &Pack, turn: &mut Turn) -> Replies {
    let (capital, place) = (pack.has("capital.ask", &turn.t), pack.has("where.ask", &turn.t));
    if !capital && !place {
        return Ok(vec![]);
    }
    let (key, country, m) = if let Some((c, m)) = find(pack, &turn.t, false) {
        (if capital { "capital.is" } else { "where.is" }, c, m)
    } else if let Some((c, m)) = find(pack, &turn.t, true) {
        (if capital { "capital.of" } else { "where.city" }, c, m)
    } else {
        return Ok(vec![]);
    };
    let continent = pack.list("continents")[country.continent];
    let text = pack.tell(turn, key, &[("country", country.name), ("capital", country.capital), ("continent", continent)]);
    // Washington, D. C. ends in a full stop of its own.
    let text = sentence(&text).replace("..", ".");
    Reply::new(600, text).slot("country", m.text(), &turn.t.clone()).only()
}
