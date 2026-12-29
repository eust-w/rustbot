//! Countries and the 47 prefectures.

use std::sync::LazyLock;

use crate::runtime::{Replies, Reply, Turn};
use crate::text::{data_lines, normalize};

struct Country {
    names: Vec<String>,
    name: &'static str,
    capital: &'static str,
    money: &'static str,
    speaks: &'static str,
    place: &'static str,
}

struct Prefecture {
    name: &'static str,
    /// Without 県 and the like.
    short: String,
    capital: &'static str,
    region: &'static str,
    known_for: &'static str,
}

fn table<const N: usize>(file: &'static str) -> impl Iterator<Item = [&'static str; N]> {
    data_lines(file).map(|line| {
        let parts: Vec<&str> = line.split('|').map(str::trim).collect();
        parts.try_into().unwrap_or_else(|_| panic!("not {N} columns: {line}"))
    })
}

static COUNTRIES: LazyLock<Vec<Country>> = LazyLock::new(|| {
    let read = |[names, capital, money, speaks, place]: [&'static str; 5]| Country {
        names: names.split('/').map(normalize).collect(),
        name: names.split('/').next().unwrap_or(names),
        capital,
        money,
        speaks,
        place,
    };
    table(include_str!("../../data/countries.txt")).map(read).collect()
});

static PREFECTURES: LazyLock<Vec<Prefecture>> = LazyLock::new(|| {
    let read = |[name, capital, region, known_for]: [&'static str; 4]| {
        let short = if name == "北海道" { name } else { name.trim_end_matches(['県', '府', '都']) };
        Prefecture { name, short: short.into(), capital, region, known_for }
    };
    table(include_str!("../../data/prefectures.txt")).map(read).collect()
});

/// The country a line names, and how it names it.
fn country(text: &str) -> Option<(&'static Country, &'static str)> {
    let named = COUNTRIES.iter().flat_map(|c| c.names.iter().map(move |n| (c, n.as_str())));
    named.filter(|(_, n)| text.contains(n)).max_by_key(|(_, n)| n.chars().count())
}

fn prefecture(text: &str) -> Option<(&'static Prefecture, &'static str)> {
    // 京都 is in 東京都 too, so the longest name found first wins.
    let named = PREFECTURES.iter().flat_map(|p| [(p, p.name), (p, p.short.as_str())]);
    named.filter(|(_, n)| text.contains(n)).min_by_key(|(_, n)| (text.find(n), std::cmp::Reverse(n.len())))
}

pub fn respond(turn: &mut Turn) -> Replies {
    let t = &turn.t;
    let reply = |text: String, old: &str| Reply::new(600, text).slot("place", old, t).only();
    if re!("県庁所在地|県庁|道庁|府庁|都庁").is_match(t) {
        if let Some((p, old)) = prefecture(t) {
            let seat = if p.name == "東京都" {
                "都庁は新宿区にあります".into()
            } else {
                format!("{}の{}庁所在地は{}です", p.name, p.name.chars().last().unwrap_or('県'), p.capital)
            };
            return reply(format!("{seat}。"), old);
        }
    }
    if re!("首都").is_match(t) {
        // 「パリはどこの首都」
        if re!("どこの(?:国の)?首都|首都(?:が|は).{1,10}(?:の国|は?どこの国)").is_match(t) {
            let found = COUNTRIES.iter().find(|c| t.contains(&normalize(c.capital)));
            return match found {
                Some(c) => reply(format!("{}は{}の首都です。", c.capital, c.name), c.capital),
                None => Ok(vec![]),
            };
        }
        if let Some((c, old)) = country(t) {
            let note = if c.name == "日本" { "首都は東京です。" } else { "" };
            return if note.is_empty() {
                reply(format!("{}の首都は{}です。", c.name, c.capital), old)
            } else {
                reply(format!("日本の{note}"), old)
            };
        }
        if let Some(m) = re!("(.{2,10}?)の首都(?:は|って)?(?:どこ|何)?").search(t) {
            return Reply::new(400, format!("{}の首都は、すみません、私の表に入っていません。", m.str(1)))
                .slot("place", m.str(1), t)
                .only();
        }
    }
    if re!("通貨|お金の単位").is_match(t) {
        if let Some((c, old)) = country(t) {
            return reply(format!("{}の通貨は{}です。", c.name, c.money), old);
        }
    }
    if re!("公用語|何語|言葉は|言語").is_match(t) {
        if let Some((c, old)) = country(t) {
            return reply(format!("{}では主に{}が使われています。", c.name, c.speaks), old);
        }
    }
    if re!("何県|なに県|どこの県|何地方|どこの?都道府県").is_match(t) {
        if let Some(p) = PREFECTURES.iter().find(|p| t.contains(p.capital.trim_end_matches('市')) && !t.contains(p.name)) {
            return reply(format!("{}は{}にあります。", p.capital, p.name), p.capital.trim_end_matches('市'));
        }
    }
    if re!("名物|名産|特産|有名|おすすめ|観光|何がある|見どころ|おいしい|グルメ|お土産").is_match(t)
    {
        if let Some((p, old)) = prefecture(t) {
            return reply(format!("{}といえば、{}が知られています。", p.name, p.known_for), old);
        }
    }
    if re!("どこ(?:に|の|$|です)|何地方|どの(?:あたり|辺)|大陸").is_match(t) && !re!("県庁|首都|首府|私|住").is_match(t)
    {
        if let Some((c, old)) = country(t).filter(|(c, n)| turn.core.starts_with(n) && c.name != "日本") {
            return reply(format!("{}は{}にある国です。首都は{}です。", c.name, c.place, c.capital), old);
        }
        if let Some((p, old)) = prefecture(t).filter(|(_, n)| turn.core.starts_with(n)) {
            return reply(format!("{}は{}地方にあります。", p.name, p.region), old);
        }
    }
    if re!("都道府県").is_match(t) && re!("いくつ|何個|全部で").is_match(t) {
        return Reply::new(600, "1都1道2府43県の、合わせて47です。").only();
    }
    if let Some((p, old)) = prefecture(t).filter(|(p, _)| turn.core == p.name || turn.core == p.short) {
        return Reply::new(
            420,
            format!("{}は{}地方にあり、県庁所在地は{}、{}が知られています。", p.name, p.region, p.capital, p.known_for)
                .replace("東京都は関東地方にあり、県庁所在地は新宿区、", "東京都は関東地方にある日本の首都で、"),
        )
        .slot("place", old, t)
        .only();
    }
    if let Some((c, old)) = country(t).filter(|(_, n)| turn.core == *n) {
        return Reply::new(420, format!("{}は{}にある国です。首都は{}、通貨は{}です。", c.name, c.place, c.capital, c.money))
            .slot("place", old, t)
            .only();
    }
    Ok(vec![])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn there_are_47_prefectures() {
        assert_eq!(PREFECTURES.len(), 47);
        assert_eq!(prefecture("東京都の人口").map(|p| p.0.name), Some("東京都"));
        assert_eq!(prefecture("京都の名物").map(|p| p.0.name), Some("京都府"));
    }

    #[test]
    fn no_country_is_listed_twice() {
        let mut names: Vec<_> = COUNTRIES.iter().flat_map(|c| &c.names).collect();
        let all = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), all);
    }
}
