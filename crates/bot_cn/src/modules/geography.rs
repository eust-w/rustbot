//! Countries with their capitals, languages and currencies; provinces with their capitals, short names
//! and specialities.

use std::sync::LazyLock;

use crate::re::any_of;
use crate::runtime::{Replies, Reply, Turn};
use crate::text::data_lines;

/// A row of a table, and every name it goes by, in the order of the file.
struct Table {
    rows: Vec<Vec<&'static str>>,
    names: Vec<(&'static str, usize)>,
}

impl Table {
    fn read(file: &'static str) -> Table {
        let mut table = Table { rows: Vec::new(), names: Vec::new() };
        for line in data_lines(file) {
            let row: Vec<&str> = line.split('|').collect();
            let names = std::iter::once(row[0]).chain(row[1].split('/').filter(|a| !a.is_empty()));
            table.names.extend(names.map(|n| (n, table.rows.len())));
            table.rows.push(row);
        }
        table
    }

    /// The row a name stands for; a later line wins.
    fn get(&self, name: &str) -> Option<&[&'static str]> {
        self.names.iter().rfind(|n| n.0 == name).map(|n| self.rows[n.1].as_slice())
    }

    fn pattern(&self) -> String {
        any_of(self.names.iter().map(|n| n.0))
    }
}

/// name | aliases | capital | continent | languages | currency
static COUNTRIES: LazyLock<Table> = LazyLock::new(|| Table::read(include_str!("../../data/countries.txt")));
/// name | aliases | short name | capital | food；places
static PROVINCES: LazyLock<Table> = LazyLock::new(|| Table::read(include_str!("../../data/provinces.txt")));

#[derive(Clone, Copy)]
enum Place {
    Country(&'static [&'static str]),
    Province(&'static [&'static str]),
}

static CAPITALS: LazyLock<Vec<(&str, Place)>> = LazyLock::new(|| {
    let countries = COUNTRIES.rows.iter().map(|r| (r[2].split('（').next().unwrap_or(r[2]), Place::Country(r)));
    let provinces = PROVINCES.rows.iter().filter(|r| r[0] != r[3]).map(|r| (r[3], Place::Province(r)));
    countries.chain(provinces).collect()
});

fn capital(name: &str) -> Option<Place> {
    CAPITALS.iter().find(|c| c.0 == name).map(|c| c.1)
}

static C: LazyLock<String> = LazyLock::new(|| format!("({})", COUNTRIES.pattern()));
static P: LazyLock<String> = LazyLock::new(|| format!("({})", PROVINCES.pattern()));
static CITY: LazyLock<String> = LazyLock::new(|| format!("({})", any_of(CAPITALS.iter().map(|c| c.0))));

fn seat(row: &[&str]) -> &'static str {
    if row[1].contains("自治区") {
        "首府"
    } else {
        "省会"
    }
}

/// 「中国」 is also in 「中国四大名著」, so the question has to come straight after the name.
pub fn respond(turn: &mut Turn) -> Replies {
    Ok(country(turn).or_else(|| province(turn)).or_else(|| counts(turn)).into_iter().collect())
}

fn country(turn: &Turn) -> Option<Reply> {
    let text = &turn.t;
    let place = |score, name: &str, reply: String| Some(Reply::new(score, reply).slot("place", name, &turn.n));
    if let Some(m) = re!("%s的?(?:首都|京城|都城)", C).search(text) {
        let row = COUNTRIES.get(m.str(1))?;
        return place(470, m.str(1), format!("{}的首都是{}。", row[0], row[2]));
    }
    if let Some(m) = re!("%s是(?:哪个|哪|什么)(?:国家|国|省|地方)?的?(?:首都|省会|首府)", CITY).search(text) {
        let city = m.str(1);
        let (row, kind) = match capital(city)? {
            Place::Country(row) => (row, "首都"),
            Place::Province(row) => (row, seat(row)),
        };
        return place(470, city, format!("{city}是{}的{kind}。", row[0]));
    }
    let asks = re!("什么|啥|哪").is_match(text);
    let language =
        re!("%s(?:人|那边|那里)?(?:是)?(?:说|讲|用|使用)?的?(?:官方)?(?:什么|啥|哪种|哪国)?(?:语言|话|语)(?:是什么|是啥)?", C);
    if let Some(m) = language.search(text).filter(|_| asks && !text.contains("怎么")) {
        let row = COUNTRIES.get(m.str(1))?;
        return place(465, m.str(1), format!("{}的官方语言是{}。", row[0], row[4]));
    }
    let money = re!("%s(?:人|那边|那里)?(?:是)?(?:用|花|使用)?的?(?:什么|啥|哪种)?(?:货币|钱)(?:是什么|是啥|叫什么)?", C);
    if let Some(m) = money.search(text).filter(|_| asks) {
        let row = COUNTRIES.get(m.str(1))?;
        return place(465, m.str(1), format!("{}用的是{}。", row[0], row[5]));
    }
    let m = re!("%s(?:是)?(?:在|属于|位于)(?:哪个|哪|什么)(?:大?洲|里|儿|大陆|地方)?", C).search(text)?;
    let row = COUNTRIES.get(m.str(1))?;
    place(465, m.str(1), format!("{}在{}，首都是{}。", row[0], row[3], row[2]))
}

fn province(turn: &Turn) -> Option<Reply> {
    let text = &turn.t;
    let place = |score, name: &str, reply: String| Some(Reply::new(score, reply).slot("place", name, &turn.n));
    if let Some(m) = re!("%s的?(?:省会|首府|行政中心)", P).search(text) {
        let row = PROVINCES.get(m.str(1))?;
        if row[0] == row[3] {
            let kind = if ["香港", "澳门"].contains(&row[0]) { "特别行政区" } else { "直辖市" };
            return Some(Reply::new(470, format!("{}本身就是{kind}，没有省会。", row[0])));
        }
        return place(470, m.str(1), format!("{}的{}是{}。", row[0], seat(row), row[3]));
    }
    if let Some(m) = re!("%s的?(?:简称|车牌)", P).search(text) {
        let row = PROVINCES.get(m.str(1))?;
        return place(470, m.str(1), format!("{}的简称是{}。", row[0], row[2]));
    }
    let short = re!(r#"[「"“]?([\u4e00-\u9fff])[」"”]?是(?:哪个|哪|什么)(?:省份?|地方|直辖市|自治区)的?简称"#);
    if let Some(m) = short.search(&turn.n) {
        let names = |row: &[&str]| re!("也称|[（）]").remove(row[2]);
        let found = PROVINCES.rows.iter().find(|r| names(r).contains(m.str(1)) && r[2].chars().count() != 3);
        if let Some(row) = found {
            return Some(Reply::new(470, format!("「{}」是{}的简称。", m.str(1), row[0])));
        }
    }
    let visit = re!("(?:%s|%s)(?:有什么|有啥|有哪些|的)?(?:特产|好吃的|美食|小吃|好玩的|景点|特色|值得去)", P, CITY)
        .search(text)
        .or_else(|| re!("去(?:%s|%s)(?:玩|旅游|旅行)", P, CITY).search(text))?;
    let name = visit.either(1, 2);
    let (row, shown) = match (PROVINCES.get(name), capital(name)) {
        (Some(row), _) => (row, row[0].to_string()),
        (None, Some(Place::Province(row))) => (row, format!("{name}所在的{}", row[0])),
        _ => return None,
    };
    let (food, places) = row[4].split_once('；')?;
    place(460, name, format!("{shown}：吃的可以试试{food}；去处有{places}。"))
}

fn counts(turn: &Turn) -> Option<Reply> {
    let reply = if turn.has(re!("(?:中国|我国|全国)(?:一共|总共)?有(?:多少|几)个?(?:省|省份|省级行政区)"))
    {
        "中国有 34 个省级行政区：23 个省、5 个自治区、4 个直辖市和 2 个特别行政区。"
    } else if turn.has(re!("(?:四|哪几|哪些|几)个?(?:大)?直辖市")) {
        "4 个直辖市：北京、天津、上海、重庆。"
    } else if turn.has(re!("(?:五|哪几|哪些|几)个?(?:大)?自治区")) {
        "5 个自治区：内蒙古、广西、西藏、宁夏、新疆。"
    } else {
        return None;
    };
    Some(Reply::new(480, reply))
}
