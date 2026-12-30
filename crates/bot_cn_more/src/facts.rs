//! Questions on single facts: people, works, places and chemical elements.
//!
//! What a question asks is read from its pattern, and what it is about is looked up by name. A name that
//! is not in the tables gets no answer, so a pattern may be generous.

use std::collections::HashMap;
use std::sync::LazyLock;

use bot_cn::text::{bare, normalize};
use chrono::{Datelike, NaiveDate};
use rules::re::Re;
use rules::runtime::{Replies, Reply, Turn};
use rules::text::data_lines;

/// Rows of cells between `|`, found by name. Of several with one name the first, which is the best known,
/// is meant; and what is called so comes before what is only also called so.
struct Table {
    rows: Vec<Vec<&'static str>>,
    names: HashMap<String, Vec<usize>>,
}

/// [`key`] of a name in the tables, which are simplified already: there are too many for the whole of it.
fn plain(name: &str) -> String {
    name.chars().filter(|c| c.is_alphanumeric() || "+%.#-".contains(*c)).flat_map(char::to_lowercase).collect()
}

fn key(name: &str) -> String {
    bare(&normalize(name))
}

impl Table {
    /// `name` is the column of the name, which the other names follow. `parts` also takes the last parts of a
    /// foreign name, such as 爱因斯坦 of 阿尔伯特·爱因斯坦, and `short` those of one character.
    fn new(file: &'static str, name: usize, parts: bool, short: bool) -> Table {
        let rows: Vec<Vec<&str>> = data_lines(file).map(|l| l.split('|').collect()).collect();
        let mut names: HashMap<String, Vec<usize>> = HashMap::new();
        let mut add = |name: &str, row: usize| {
            let name = plain(name);
            if name.chars().count() > usize::from(!short) {
                let rows = names.entry(name).or_default();
                if !rows.contains(&row) {
                    rows.push(row);
                }
            }
        };
        let last_parts = |full: &str| -> Vec<String> {
            let parts: Vec<&str> = full.split(['·', '・', '-']).collect();
            (1..parts.len()).map(|i| parts[i..].concat()).collect()
        };
        for (i, row) in rows.iter().enumerate() {
            add(row[name], i);
            // 北京 for 北京市.
            add(row[name].trim_end_matches('市'), i);
        }
        if parts {
            for (i, row) in rows.iter().enumerate() {
                last_parts(row[name]).iter().for_each(|p| add(p, i));
            }
        }
        for (i, row) in rows.iter().enumerate() {
            for other in row[name + 1].split('/') {
                add(other, i);
                if parts {
                    last_parts(other).iter().for_each(|p| add(p, i));
                }
            }
        }
        Table { rows, names }
    }

    fn find(&self, name: &str) -> Option<&[&'static str]> {
        self.all(name).first().map(|i| self.rows[*i].as_slice())
    }

    /// Every row of the name: a book and the film made of it.
    fn all(&self, name: &str) -> &[usize] {
        self.names.get(name).map_or(&[], Vec::as_slice)
    }
}

static PEOPLE: LazyLock<Table> = LazyLock::new(|| Table::new(include_str!("../data/facts/people.txt"), 0, true, false));
static WORKS: LazyLock<Table> = LazyLock::new(|| Table::new(include_str!("../data/facts/works.txt"), 0, false, false));
static PLACES: LazyLock<Table> = LazyLock::new(|| Table::new(include_str!("../data/facts/places.txt"), 1, false, false));
static COUNTRIES: LazyLock<Table> =
    LazyLock::new(|| Table::new(include_str!("../../bot_cn/data/countries.txt"), 0, false, false));
/// Number, symbol, name.
static ELEMENTS: LazyLock<Vec<Vec<&str>>> =
    LazyLock::new(|| data_lines(include_str!("../data/facts/elements.txt")).map(|l| l.split('|').collect()).collect());
/// Name, other names, formula.
static FORMULAS: LazyLock<Table> = LazyLock::new(|| Table::new(include_str!("../data/facts/formulas.txt"), 0, false, true));

// The columns, as `tools/wikidata.py` writes them.
mod person {
    pub const NAME: usize = 0;
    pub const ABOUT: usize = 2;
    pub const BORN: usize = 3;
    pub const DIED: usize = 4;
    pub const NATION: usize = 5;
    pub const JOB: usize = 6;
    pub const SPOUSE: usize = 7;
    pub const TALL: usize = 8;
}
mod work {
    pub const NAME: usize = 0;
    pub const ABOUT: usize = 2;
    pub const AUTHOR: usize = 3;
    pub const DIRECTOR: usize = 4;
    pub const PAINTER: usize = 5;
    pub const DATE: usize = 6;
    pub const CAST: usize = 7;
}
mod place {
    pub const KIND: usize = 0;
    pub const NAME: usize = 1;
    pub const ABOUT: usize = 3;
    pub const COUNTRY: usize = 4;
    pub const PEOPLE: usize = 5;
    pub const AREA: usize = 6;
    pub const HEIGHT: usize = 7;
    pub const LENGTH: usize = 8;
    pub const BORDERS: usize = 10;
}

#[derive(Clone, Copy, PartialEq)]
enum Ask {
    Who,
    Born,
    Died,
    Age,
    Nation,
    Maker,
    MadeBy,
    Published,
    Spouse,
    Cast,
    Names,
    Borders,
    People,
    Area,
    Height,
    Length,
    Where,
    Language,
    Money,
    Symbol,
    Number,
    Formula,
}

/// Each question with its patterns. The subject is the first group that matched, and empty when the line
/// leaves it out: 「哪年出生的」.
static QUESTIONS: LazyLock<Vec<(Ask, Re)>> = LazyLock::new(|| {
    use Ask::*;
    let when = "(?:哪一?年|什么时候|啥时候|什么时间|何时|几几年|哪个年代|多少年|哪天|几月几号)";
    let maker = "(?:谁|哪位|哪个人|什么人|哪个(?:作家|作者|导演|画家))";
    let made = "(?:写|画|拍|导演?|执导|创作|作|著|编)";
    let ask = |ask, pattern: String| (ask, Re::new(&pattern));
    vec![
        ask(Formula, "(.+?)的?(?:化学式|分子式|化学方程式)(?:是什么|是啥|怎么写|是|叫什么)?".into()),
        ask(Symbol, "(.+?)(?:元素)?的?(?:化学|元素)符号(?:是什么|是啥|怎么写|是)?|(.+?)用什么(?:符号|字母)表示".into()),
        ask(Number, "(.+?)(?:元素)?的?(?:原子序数|质子数)(?:是多少|是几|是|多少)?|(.+?)(?:元素)?(?:是|排)?(?:在?元素周期表里?)?(?:的)?(?:第几号?|几号)(?:个|位)?元素?".into()),
        ask(Spouse, "(.*?)的?(?:老婆|老公|妻子|丈夫|太太|夫人|爱人|配偶|媳妇)(?:是|叫)?(?:谁|什么(?:名字)?|哪位|哪个|啥)?|(.*?)(?:跟|和)谁结(?:过|的|了)?婚(?:的|了)?|(.*?)嫁给(?:了)?谁(?:了)?|(.*?)娶(?:了)?谁(?:了)?".into()),
        ask(Cast, "(.*?)(?:是)?谁(?:主)?演的|(.*?)的?(?:主演|演员|男主角?|女主角?|男女主角?)(?:都)?(?:是|有|叫)?(?:谁|哪些人?|什么|啥)?(?:演的)?".into()),
        ask(Names, "(.*?)的?(?:本名|原名|真名|别名|别称|外号|字|号|又叫|也叫|还叫)(?:是|叫)?(?:什么|啥)(?:名字)?|(.*?)的?(?:本名|原名|真名|别名)".into()),
        ask(Borders, "(?:哪些|哪几个|什么)国家(?:和|跟|与|挨着)(.+?)(?:接壤|相邻|挨着|交界)?|(.*?)(?:和|跟|与)?(?:哪些|哪几个|哪个|什么|几个|多少个?)国家?(?:接壤|相邻|挨着|交界|是邻居)|(.*?)的?(?:邻国|周边国家)(?:有|是)?(?:哪些|哪几个|什么|几个)?".into()),
        ask(Born, format!("(.*?)(?:到底)?是?(?:在|生)?{when}(?:出生|生|诞生)(?:的|人)*(?:呢)?|(.*?)的?(?:出生日期|出生年份|出生时间|出生年月|生日|诞辰)(?:是.*)?|(.*?)(?:出生|生)(?:于|在|是){when}")),
        ask(Died, format!("(.*?)是?(?:在)?{when}(?:去世|死|逝世|过世|离世|走|没|牺牲|驾崩|病逝)(?:的|了|掉)*|(.*?)的?(?:去世时间|忌日|逝世时间)(?:是.*)?|(.*?)(?:死|逝世|去世)(?:于|在|是){when}")),
        ask(Age, "(.*?)(?:今年|现在)?(?:多大(?:年纪|岁数|了)?|几岁了?|多少岁了?|高寿|活了(?:多少岁|多久|多少年|几岁)|享年(?:多少岁?|几岁)|多少岁(?:死|去世)的)".into()),
        ask(Maker, format!("(.*?)是?(?:由)?{maker}(?:{made})(?:的|出来的)?|{maker}{made}(?:的|了|过)(.+)|(.*?)的(?:原?作者|导演|原著|画家)(?:是|叫)?(?:谁|哪位|哪个人|什么人?|什么名字|啥)?|(.*?)(?:原?作者|导演)(?:是谁|是哪位|叫什么)")),
        ask(MadeBy, "(.*?)(?:都)?(?:写|画|拍|导演?|执导|创作)(?:过|了|的)(?:哪些|什么|啥|几部|多少)(?:有名的|著名的|好看的)?(?:书|作品|小说|电影|片子?|画|诗|剧|东西)?|(.*?)(?:都)?有(?:哪些|什么|啥)(?:有名的?|著名的?|好看的?)?(?:代表作品?|作品|小说|电影|书|画)|(.*?)的?(?:代表作|作品|成名作|名作)(?:品)?(?:都)?(?:有|是)?(?:哪些|什么|啥|哪部|哪本)?".into()),
        ask(Published, format!("(.*?)是?(?:在)?{when}(?:的书|的电影|的片子?|上映|出版|发表|写|拍|画|完成|创作|发行)(?:的|完的|出来的)*")),
        ask(People, "(.*?)(?:现在|目前|一共|总共|大概|大约)*(?:有)?(?:多少|几个?)(?:人口?|个人|亿人|万人|亿人口|亿|口人)|(.*?)的?(?:总)?人口(?:数量|总数|数)?(?:大概|大约)?(?:是|有)?(?:多少|几亿)?".into()),
        ask(Area, "(.*?)的?(?:国土|占地|总)?面积(?:有|是)?(?:多大|多少|是多少)?|(.*?)(?:有|到底有)?多大|(.*?)有?多少平方(?:公里|千米)".into()),
        ask(Height, "(.*?)的?(?:海拔|高度|身高)(?:有|是)?(?:多高|多少米?|几米)?|(.*?)(?:有|到底有)?(?:多高|多少米高?)".into()),
        ask(Length, "(.*?)的?(?:全长|长度|总长)(?:有|是)?(?:多少(?:公里|千米)?|多长)?|(.*?)(?:有|到底有)?(?:多长|多少(?:公里|千米)长?)".into()),
        ask(Language, "(.*?)(?:人)?(?:都)?(?:是)?(?:说|讲|用)(?:的)?(?:什么|啥|哪种|哪国)(?:语言?|话)的?|(.*?)的?(?:官方)?(?:语言|母语)(?:是|有)?(?:什么|啥|哪些|哪种)?".into()),
        ask(Money, "(.*?)(?:人)?(?:那边|那里)?(?:都)?(?:是)?(?:用|花|使用)(?:的)?(?:什么|啥|哪种|哪国)(?:钱|货币|币)的?|(.*?)的?(?:法定)?(?:货币|钱|钱币)(?:单位)?(?:是|叫|用)?(?:什么|啥|哪种)?(?:名字|钱)?".into()),
        ask(Nation, "(.*?)(?:到底)?(?:是|属于|出生在|来自|生在)?(?:哪国|哪个国家|什么国家|哪一国|哪个国|哪里|哪儿|哪个朝代|哪朝|哪个朝|什么朝代|什么朝|什么时代|哪个时期|什么国籍)(?:时期|时候|那边)?(?:的|人|作家|诗人|画家|科学家|演员|皇帝|城市)*|(.*?)的?(?:国籍)(?:是.*)?".into()),
        ask(Where, "(.*?)(?:是|位于|属于|坐落)?(?:在|于)?(?:哪里|哪儿|哪|哪个国家|哪个地方|什么地方|哪个大?洲|哪个位置|什么位置|哪国|哪个省)(?:的|呢|啊)*".into()),
        ask(Who, "(.*?)(?:到底|究竟)?(?:是谁|是什么人|是何许人也?|是哪位|是什么来头|是何人|是个?(?:做|干)(?:什么|啥|嘛)的?|(?:做|干)(?:什么|啥|嘛)的|的(?:职业|身份|生平|简介|资料|故事)(?:是什么)?|什么来头|是(?:什么|啥)|何许人也)|(?:谁是|什么是|(?:给我)?(?:介绍|讲讲|说说|聊聊|讲|说|科普)(?:一下|下)?|了解|听说过|认识|认不认识|听过|知不知道)(.+?)(?:吗|这个人|是谁|这个人吗)?".into()),
    ]
});

/// What stands for the thing just talked about.
const IT: &str = "(?:那|那么|所以)?(?:他|她|它|这个?人|那个?人|此人|这位|这本书|这部(?:电影|小说|书|片子)|这幅画|这首诗|那里|那儿|那边|这里|这个(?:国家|城市|地方)|这座(?:山|城市)|这条河|人家)?(?:又|也|的|都)?";

/// A date as `tools/wikidata.py` writes it.
fn date(text: &str) -> Option<(i32, Option<(u32, u32)>)> {
    let before = text.starts_with('-');
    let mut parts = text.trim_start_matches('-').split('-').map(|p| p.parse::<u32>().ok());
    let year = parts.next()?? as i32;
    let day = parts.next().flatten().zip(parts.next().flatten());
    Some((if before { -year } else { year }, day))
}

fn year_of(year: i32) -> String {
    if year < 0 {
        format!("公元前 {} 年", -year)
    } else {
        format!("{year} 年")
    }
}

fn say_date(text: &str) -> Option<String> {
    let (year, day) = date(text)?;
    Some(match day {
        Some((month, day)) => format!("{} {month} 月 {day} 日", year_of(year)),
        None => year_of(year),
    })
}

/// 1240000000 as 「12.4 亿」.
fn big(n: f64) -> String {
    let short = |x: f64| {
        let digits = if x >= 100.0 {
            0
        } else if x >= 10.0 {
            1
        } else {
            2
        };
        let text = format!("{x:.digits$}");
        if text.contains('.') {
            text.trim_end_matches('0').trim_end_matches('.').to_string()
        } else {
            text
        }
    };
    if n >= 1e8 {
        format!("{} 亿", short(n / 1e8))
    } else if n >= 1e4 {
        format!("{} 万", short(n / 1e4))
    } else {
        format!("{n:.0}")
    }
}

/// Square metres as 「998 万平方公里」.
fn square(metres: f64) -> String {
    let n = metres / 1e6;
    if n < 100.0 {
        return format!("{} 平方公里", format!("{n:.2}").trim_end_matches('0').trim_end_matches('.'));
    }
    let said = big(n);
    let space = if said.ends_with(['万', '亿']) { "" } else { " " };
    format!("{said}{space}平方公里")
}

fn number(cell: &str) -> Option<f64> {
    cell.split('@').next()?.parse().ok().filter(|n| *n > 0.0)
}

fn list(cell: &str) -> String {
    cell.split('/').collect::<Vec<_>>().join("、").replace("中华人民共和国", "中国")
}

/// The dates are said apart from the description, so they go from it.
fn about(cell: &str) -> String {
    re!(r"[(（][^()（）]*\d[^()（）]*[)）]").remove(cell).trim_end_matches(['。', '.', ',', '，', ' ']).to_string()
}

/// What a line is about, by the tables that know it.
#[derive(Clone, Copy, Default)]
struct Subject {
    person: Option<&'static [&'static str]>,
    works: &'static [usize],
    place: Option<&'static [&'static str]>,
    country: Option<&'static [&'static str]>,
}

impl Subject {
    fn find(name: &str) -> Subject {
        let look = |name: &str| Subject {
            person: PEOPLE.find(name),
            works: WORKS.all(name),
            place: PLACES.find(name),
            country: COUNTRIES.find(name),
        };
        let found = look(name);
        if found.known() {
            return found;
        }
        // 「简爱的作者」 is a person.
        if let Some(m) = re!("(.+?)的(?:原?作者|导演|画家)").full(name) {
            return Subject { person: look(m.str(1)).maker(), ..Subject::default() };
        }
        let plain = re!("^(?:那个?|这个?|著名的?|伟大的?|历史上的?|古代的?|小说|电影|名画|(?:大)?(?:诗人|作家|科学家|画家|导演|歌手|歌星|明星|演员|音乐家|皇帝|将军|数学家|物理学家|哲学家))+|\
             (?:这|那)(?:本|部|幅|首|个|座|条|位)(?:书|小说|电影|片子|名画|画|诗|人|国家|城市|山|河|剧)?$|(?:他|她|它|这个?人|到底|究竟|先生|女士|的?原著|的)$")
        .remove(name);
        if plain.is_empty() {
            Subject::default()
        } else {
            look(&plain)
        }
    }

    fn known(&self) -> bool {
        self.person.is_some() || !self.works.is_empty() || self.place.is_some() || self.country.is_some()
    }

    /// The best known of the works that has something in a column.
    fn work(&self, column: usize) -> Option<&'static [&'static str]> {
        self.works.iter().map(|i| WORKS.rows[*i].as_slice()).find(|r| !r[column].is_empty())
    }

    /// The person who made the work.
    fn maker(&self) -> Option<&'static [&'static str]> {
        let columns = [work::AUTHOR, work::PAINTER, work::DIRECTOR];
        let maker = columns.iter().find_map(|c| Some(self.work(*c)?[*c]))?;
        PEOPLE.find(&key(maker.split('/').next()?))
    }

    fn name(&self) -> Option<&'static str> {
        let named = |row: Option<&'static [&'static str]>, column: usize| row.map(|r| r[column]);
        named(self.person, person::NAME)
            .or(named(self.work(work::NAME), work::NAME))
            .or(named(self.country, 0))
            .or(named(self.place, place::NAME))
    }
}

fn who(row: &[&str]) -> String {
    let name = row[person::NAME];
    let years = match (date(row[person::BORN]), date(row[person::DIED])) {
        (Some(b), Some(d)) => format!("（{}—{}）", year_of(b.0), year_of(d.0)),
        (Some(b), None) if b.0 > 1900 => format!("（{}出生）", year_of(b.0)),
        _ => String::new(),
    };
    let about = about(row[person::ABOUT]);
    let about = if about.is_empty() { format!("{}{}", list(row[person::NATION]), list(row[person::JOB])) } else { about };
    let job = list(row[person::JOB]);
    let job = if about.chars().count() < 8 && !job.is_empty() && !about.contains(&job) {
        format!("。身份：{job}")
    } else {
        String::new()
    };
    format!("{name}{years}：{about}{job}。")
}

fn where_is(row: &[&str]) -> Option<String> {
    let (name, about) = (row[place::NAME], about(row[place::ABOUT]));
    let country = list(row[place::COUNTRY]);
    let within = if country.is_empty() || country == name { String::new() } else { format!("在{country}") };
    match (within.is_empty(), about.is_empty()) {
        (true, true) => None,
        (false, true) => Some(format!("{name}{within}。")),
        (true, false) => Some(format!("{name}：{about}。")),
        (false, false) => Some(format!("{name}{within}：{about}。")),
    }
}

/// The works someone wrote, painted or directed, the best known first.
fn works_of(name: &str, columns: &[usize]) -> Vec<&'static str> {
    let by = |row: &&Vec<&'static str>| columns.iter().any(|c| row[*c].split('/').any(|n| n == name));
    let mut found: Vec<&str> = Vec::new();
    for row in WORKS.rows.iter().filter(by) {
        if !found.contains(&row[work::NAME]) && found.len() < 5 {
            found.push(row[work::NAME]);
        }
    }
    found
}

fn answer(ask: Ask, name: &str, s: Subject, turn: &Turn) -> Option<String> {
    let person = || s.person.or_else(|| s.maker());
    let called = s.name().unwrap_or(name);
    match ask {
        Ask::Who => {
            // A work or a place is asked for with 是什么, and 是谁 of a book is its author.
            if let Some(row) = s.person {
                return Some(who(row));
            }
            // A short title is more often the word itself: 「苹果是什么」 does not ask for the film.
            // So is one that something is known about: 「人工智能是什么」.
            let known = || crate::asked::closest(&turn.core).is_some_and(|c| c.like > 0.3);
            let titled = turn.raw.contains('《')
                || re!("书|小说|电影|画|诗|剧").is_match(&turn.core)
                || name.chars().count() > 2 && !known();
            if let Some(row) = s.work(work::ABOUT).or(s.work(work::NAME)).filter(|_| titled) {
                let mut text = format!("《{}》：{}。", row[work::NAME], about(row[work::ABOUT]));
                if row[work::ABOUT].is_empty() {
                    text = format!("《{}》。", row[work::NAME]);
                }
                return Some(text + &answer(Ask::Maker, name, s, turn).unwrap_or_default());
            }
            where_is(s.place?)
        }
        Ask::Born => {
            let row = person()?;
            Some(format!("{}生于 {}。", row[person::NAME], say_date(row[person::BORN])?))
        }
        Ask::Died => {
            let row = person()?;
            if row[person::DIED].is_empty() {
                let (year, _) = date(row[person::BORN]).filter(|b| b.0 > 1920)?;
                return Some(format!(
                    "我的资料里{}（{} 年出生）还在世，不过资料不会自己更新，请以最新消息为准。",
                    row[person::NAME],
                    year
                ));
            }
            Some(format!("{}于 {}去世。", row[person::NAME], say_date(row[person::DIED])?))
        }
        Ask::Age => {
            let row = person()?;
            let (born, day) = date(row[person::BORN])?;
            let name = row[person::NAME];
            if let Some((died, last)) = date(row[person::DIED]) {
                let years = died - born - i32::from(born < 0 && died > 0) - i32::from(day.zip(last).is_some_and(|(b, d)| d < b));
                return Some(format!("{name}活了大约 {years} 岁（{}—{}）。", year_of(born), year_of(died)));
            }
            let today = turn.now.date();
            let had = day.and_then(|(m, d)| NaiveDate::from_ymd_opt(today.year(), m, d)).is_none_or(|b| today >= b);
            let years = today.year() - born - i32::from(!had);
            (born > 1920).then(|| format!("{name}生于 {}，今年 {years} 岁。", say_date(row[person::BORN]).unwrap_or_default()))
        }
        Ask::Nation => {
            if let Some(row) = person() {
                let nation = list(row[person::NATION]);
                let about = about(row[person::ABOUT]);
                return match (nation.is_empty(), about.is_empty()) {
                    (true, true) => None,
                    (true, false) => Some(format!("{}：{about}。", row[person::NAME])),
                    (false, true) => Some(format!("{}：{nation}人。", row[person::NAME])),
                    (false, false) => Some(format!("{}的国籍或朝代：{nation}（{about}）。", row[person::NAME])),
                };
            }
            answer(Ask::Where, name, s, turn)
        }
        Ask::Maker => {
            let by = |column: usize, says: &str| {
                let row = s.work(column)?;
                Some(format!("《{}》{says}{}。", row[work::NAME], list(row[column])))
            };
            let written = || by(work::AUTHOR, "的作者是").or_else(|| by(work::PAINTER, "的画家是"));
            let directed = || by(work::DIRECTOR, "的导演是");
            // A film of a book has the same name.
            if re!("拍|导").is_match(&turn.core) {
                directed().or_else(written)
            } else if turn.core.contains("画的") {
                by(work::PAINTER, "的画家是")
            } else {
                written().or_else(directed)
            }
        }
        Ask::MadeBy => {
            let row = s.person?;
            let columns: &[usize] = if re!("电影|片|剧|导|拍").is_match(&turn.core) {
                &[work::DIRECTOR]
            } else if re!("画").is_match(&turn.core) {
                &[work::PAINTER]
            } else if re!("书|小说|写|诗").is_match(&turn.core) {
                &[work::AUTHOR]
            } else {
                &[work::AUTHOR, work::PAINTER, work::DIRECTOR]
            };
            let works = works_of(row[person::NAME], columns);
            (!works.is_empty()).then(|| format!("{}的作品有《{}》。", row[person::NAME], works.join("》《")))
        }
        Ask::Spouse => {
            let row = person()?;
            (!row[person::SPOUSE].is_empty())
                .then(|| format!("{}的配偶（包括以前的）：{}。", row[person::NAME], list(row[person::SPOUSE])))
        }
        Ask::Cast => {
            let row = s.work(work::CAST)?;
            Some(format!("《{}》的演员有{}等人。", row[work::NAME], list(row[work::CAST])))
        }
        Ask::Names => {
            let row = person()?;
            let names: Vec<&str> = row[1].split('/').filter(|n| !n.is_empty() && !row[0].contains(n)).take(6).collect();
            (!names.is_empty()).then(|| format!("{}又叫{}。", row[person::NAME], names.join("、")))
        }
        Ask::Borders => {
            let row = s.place.filter(|r| r[place::KIND] == "country")?;
            (!row[place::BORDERS].is_empty())
                .then(|| format!("{}的陆上或海上邻国：{}。", list(row[place::NAME]), list(row[place::BORDERS])))
        }
        Ask::Published => {
            let film = re!("上映|拍|电影").is_match(&turn.core);
            let row = s
                .work(if film { work::DIRECTOR } else { work::AUTHOR })
                .filter(|r| !r[work::DATE].is_empty())
                .or_else(|| s.work(work::DATE))?;
            Some(format!("《{}》是 {}的。", row[work::NAME], year_of(date(row[work::DATE])?.0)))
        }
        Ask::People => {
            let row = s.place?;
            let year = row[place::PEOPLE].split_once('@').map_or(String::new(), |y| format!("（{} 年的数据）", y.1));
            Some(format!("{}的人口约 {}{year}。", row[place::NAME], big(number(row[place::PEOPLE])?)))
        }
        Ask::Area => Some(format!("{}的面积约 {}。", s.place?[place::NAME], square(number(s.place?[place::AREA])?))),
        Ask::Height => {
            if let Some(row) = s.person {
                return Some(format!("{}身高约 {:.0} 厘米。", row[person::NAME], number(row[person::TALL])? * 100.0));
            }
            // How high a city lies is asked with 海拔; 多高 of a river means nothing.
            let row = s.place.filter(|r| r[place::KIND] == "mountain" || turn.core.contains("海拔"))?;
            Some(format!("{}海拔约 {:.0} 米。", row[place::NAME], number(row[place::HEIGHT])?))
        }
        Ask::Length => Some(format!("{}全长约 {:.0} 公里。", s.place?[place::NAME], number(s.place?[place::LENGTH])? / 1e3)),
        Ask::Where => s.country.map(|r| format!("{}在{}，首都是{}。", r[0], r[3], r[2])).or_else(|| where_is(s.place?)),
        Ask::Language => Some(format!("{called}的主要官方语言是{}。", s.country?[4])),
        Ask::Money => Some(format!("{called}用的是{}。", s.country?[5])),
        Ask::Symbol | Ask::Number => {
            let name = name.trim_end_matches("元素");
            let row = ELEMENTS.iter().find(|e| e[2] == name || e[1].to_lowercase() == name)?;
            Some(format!("{}的元素符号是 {}，原子序数是 {}。", row[2], row[1], row[0]))
        }
        Ask::Formula => {
            let row = FORMULAS.find(name)?;
            Some(format!("{}的化学式是 {}。", row[0], row[2]))
        }
    }
}

/// 「元素周期表第六个是什么」, 「au是什么元素」.
fn element(turn: &Turn) -> Option<String> {
    let text = &turn.core;
    let m = re!("(?:元素周期表)?(?:里|中|上)?(?:的)?第?([0-9一二三四五六七八九十百]+)(?:号|个|位)?(?:化学)?元素(?:是|叫)?(?:什么|啥|哪个)?|元素周期表(?:里|中|上)?(?:的)?第([0-9一二三四五六七八九十百]+)(?:号|个|位)?(?:化学)?(?:元素)?(?:是|叫)?(?:什么|啥|哪个)?").full(text);
    let row = if let Some(m) = m {
        let n = rules_number(m.either(1, 2))?;
        ELEMENTS.get(n.checked_sub(1)?)?
    } else {
        let m = re!("([a-z]{1,2})(?:是|代表|表示)?(?:什么|啥|哪个|哪种)(?:化学)?元素").full(text)?;
        ELEMENTS.iter().find(|e| e[1].to_lowercase() == m.str(1))?
    };
    Some(format!("{}号元素是{}，符号 {}。", row[0], row[2], row[1]))
}

/// A whole number up to 199, in digits or in Chinese.
fn rules_number(text: &str) -> Option<usize> {
    if let Ok(n) = text.parse() {
        return Some(n);
    }
    let digit = |c: char| "零一二三四五六七八九".chars().position(|d| d == c);
    let (hundreds, rest) =
        text.split_once('百').map_or((0, text), |(h, r)| (digit(h.chars().next().unwrap_or('一')).unwrap_or(1), r));
    let rest = rest.trim_start_matches('零');
    let tens = match rest.split_once('十') {
        Some((t, r)) => t.chars().next().map_or(Some(1), digit)? * 10 + r.chars().next().map_or(Some(0), digit)?,
        None => rest.chars().next().map_or(Some(0), digit)?,
    };
    Some(hundreds * 100 + tens)
}

/// 「加拿大和美国哪个大」: which of two has more of something.
fn compare(turn: &Turn) -> Option<Reply> {
    let m = re!("(.+?)(?:和|跟|与|还是|比)(.+?)(?:比)?(?:起来)?(?:哪个|谁|哪一个|哪座|哪条|哪位)?的?(?:的)?(?:更|比较)?(人口更?多|人口|人更?多|人更?少|面积更?大|面积|大|小|高|长|短|年纪大|年龄大|早|早出生|先出生|出生更?早)(?:一些|一点)?").full(&turn.core)?;
    if !turn.question && !turn.core.contains("还是") {
        return None;
    }
    let (a, b) = (Subject::find(m.str(1)), Subject::find(m.str(2)));
    let what = m.str(3);
    let column = |c: usize, unit: fn(f64) -> String| {
        let (x, y) = (a.place?, b.place?);
        Some((x[place::NAME], number(x[c])?, y[place::NAME], number(y[c])?, unit))
    };
    let (label, less, found) = if what.contains('人') {
        ("人口", what.contains('少'), column(place::PEOPLE, |n| format!("约 {}", big(n))))
    } else if what.contains('高') {
        (
            "海拔",
            false,
            column(place::HEIGHT, |n| format!("约 {n:.0} 米")).filter(|_| a.place.is_some_and(|p| p[place::KIND] == "mountain")),
        )
    } else if what.contains(['长', '短']) {
        ("长度", what == "短", column(place::LENGTH, |n| format!("约 {:.0} 公里", n / 1e3)))
    } else if re!("年|早|先").is_match(what) || a.person.is_some() && b.person.is_some() {
        let (x, y) = (a.person?, b.person?);
        let (p, q) = (date(x[person::BORN])?.0, date(y[person::BORN])?.0);
        let first = if p <= q { x } else { y };
        let text = format!(
            "{}生于 {}，{}生于 {}，{}更早。",
            x[person::NAME],
            year_of(p),
            y[person::NAME],
            year_of(q),
            first[person::NAME]
        );
        return Some(Reply::new(480, text));
    } else {
        ("面积", what == "小", column(place::AREA, |n| format!("约 {}", square(n))))
    };
    let (x, p, y, q, unit) = found?;
    let winner = if (p >= q) != less { x } else { y };
    let more = if less { "更少" } else { "更多" };
    let more = match label {
        "海拔" => "更高",
        "长度" if less => "更短",
        "长度" => "更长",
        "面积" if less => "更小",
        "面积" => "更大",
        _ => more,
    };
    Some(Reply::new(480, format!("{winner}{more}。{x}的{label}{}，{y}的{label}{}。", unit(p), unit(q))))
}

/// 「人口最多的国家」: the first of all countries by something.
fn most(turn: &Turn) -> Option<Reply> {
    let m = re!("(?:全?世界上?|全球|地球上)?(?:哪个国家|哪国)?的?(人口|面积|人|国土面积|国土)?最(多|少|大|小)的?(?:国家|国)?(?:是)?(?:哪个|哪国|哪一个|哪里|什么|谁)?(?:国家)?").full(&turn.core)?;
    if !turn.core.contains('国') {
        return None;
    }
    let people = m.str(1).contains('人') || ["多", "少"].contains(&m.str(2));
    let column = if people { place::PEOPLE } else { place::AREA };
    let mut rows: Vec<(f64, &str)> = PLACES
        .rows
        .iter()
        .filter(|r| r[place::KIND] == "country")
        .filter_map(|r| Some((number(r[column])?, r[place::NAME])))
        .collect();
    rows.sort_by(|a, b| b.0.total_cmp(&a.0));
    if ["少", "小"].contains(&m.str(2)) {
        rows.reverse();
    }
    let say = |n: f64| {
        if people {
            format!("约 {} 人", big(n)).replace("亿 人", "亿人").replace("万 人", "万人")
        } else {
            format!("约 {}", square(n))
        }
    };
    let [first, second, third] = rows.get(..3)? else { return None };
    let text =
        format!("{}，{}。往后是{}（{}）和{}（{}）。", first.1, say(first.0), second.1, say(second.0), third.1, say(third.0));
    Some(Reply::new(480, text).topic(first.1))
}

pub fn respond(turn: &mut Turn) -> Replies {
    let text = turn.core.clone();
    if text.chars().count() > 40 {
        return Ok(vec![]);
    }
    if let Some(said) = element(turn) {
        return Reply::new(480, said).only();
    }
    if let Some(reply) = most(turn).or_else(|| compare(turn)) {
        return reply.only();
    }
    for (ask, pattern) in QUESTIONS.iter() {
        let Some(m) = pattern.full(&text) else { continue };
        let asked = (1..=4).find_map(|i| m.try_get(i)).unwrap_or("");
        let again = re!(IT).full(asked).is_some();
        let subject = if again {
            let Some(topic) = turn.memory.topic.as_deref() else { continue };
            let mut subject = Subject::find(&key(topic));
            // 「简爱是谁写的」 「她是哪国人」: a person, though a book was talked about.
            if re!("他|她|人|位").is_match(asked) && subject.person.is_none() {
                subject = Subject { person: subject.maker(), ..Subject::default() };
            }
            subject
        } else {
            Subject::find(asked)
        };
        let Some(said) = answer(*ask, asked, subject, turn) else { continue };
        let old = if again { subject.name().unwrap_or(asked) } else { asked };
        // The question as it can be asked of something else.
        let question = if again { format!("{}{}", old, &text[asked.len().min(text.len())..]) } else { text.clone() };
        let reply = Reply::new(480, said).slot("fact", old, &question);
        return match subject.name() {
            Some(name) => reply.topic(name).only(),
            None => reply.only(),
        };
    }
    Ok(vec![])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_row_has_all_its_cells() {
        for (table, cells) in [(&PEOPLE, 9), (&WORKS, 8), (&PLACES, 11), (&COUNTRIES, 6), (&FORMULAS, 3)] {
            for row in table.rows.iter() {
                assert_eq!(row.len(), cells, "{row:?}");
            }
        }
        assert_eq!(ELEMENTS.len(), 118);
    }

    #[test]
    fn numbers_and_dates_are_said_plainly() {
        assert_eq!(big(123_802_000.0), "1.24 亿");
        assert_eq!(big(949.0), "949");
        assert_eq!(square(440_000.0), "0.44 平方公里");
        assert_eq!(say_date("-551").unwrap(), "公元前 551 年");
        assert_eq!(say_date("1879-3-14").unwrap(), "1879 年 3 月 14 日");
        assert_eq!([rules_number("六"), rules_number("一百一十八"), rules_number("二十")], [Some(6), Some(118), Some(20)]);
    }
}
