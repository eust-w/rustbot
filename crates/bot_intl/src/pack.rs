//! What a language brings: `data/<language>/pack.txt`, with a `key = value` on each line.
//!
//! The keys are those in [`PATTERNS`] and [`PHRASES`], and every language has all of them. A key on
//! several lines has several values: patterns are tried in turn, and of phrases one is picked at random.
//!
//! Patterns are regular expressions written as the language is, with accents and capitals evened out as
//! in a line (see [`crate::text`]). These stand for a group: `{n}` a number, `{x}` some words, `{w}` a word
//! that may be in quotes, `{l}` the name of a language, `{d}`, `{m}` and `{y}` a day, month and year.
//! `{end}` is the end of a part of a sentence. Patterns with numbers, words or dates see the line with its
//! punctuation, the others only its words.

use std::collections::{HashMap, HashSet};

use rules::number::{decimal, show, Number};
use rules::re::{any_of, Caps, Re};
use rules::runtime::{pick, Turn};
use rules::text::data_lines;

use crate::text::{bare, fold, original, sentence, Script};

const PATTERNS: &[&str] = &[
    "question",
    "polite",
    "and",
    "common",
    "followup",
    "follow.why",
    "follow.how",
    "follow.time",
    "follow.care",
    "follow.another",
    "maths.ask",
    "maths.plus",
    "maths.minus",
    "maths.times",
    "maths.over",
    "maths.squared",
    "maths.cubed",
    "maths.power",
    "maths.root",
    "maths.percent",
    "maths.half",
    "maths.double",
    "maths.triple",
    "maths.prime",
    "maths.factors",
    "maths.then",
    "unit.howmany",
    "unit.ask",
    "time.ask",
    "date.ask",
    "year.ask",
    "date.read",
    "until.ask",
    "when.ask",
    "ahead.ask",
    "ago.ask",
    "leap.ask",
    "monthdays.ask",
    "capital.ask",
    "where.ask",
    "words.ask",
    "words.meaning",
    "name.tell",
    "name.ask",
    "name.not",
    "name.am",
    "name.other",
    "age.tell",
    "age.ask",
    "city.tell",
    "city.ask",
    "job.tell",
    "job.ask",
    "like.tell",
    "like.ask",
    "dislike.tell",
    "dislike.ask",
    "allergy.tell",
    "allergy.ask",
    "other.tell",
    "other.ask",
    "note.tell",
    "all.ask",
    "forget.ask",
    "quit.ask",
    "coin.ask",
    "dice.ask",
    "random.ask",
    "choose.ask",
    "guess.ask",
    "riddle.ask",
];

const PHRASES: &[&str] = &[
    "address",
    "unsure",
    "perhaps",
    "numbers",
    "maths.zero",
    "maths.negative_root",
    "maths.big",
    "maths.is_prime",
    "maths.not_prime",
    "maths.one",
    "maths.factors_are",
    "unit.unlike",
    "weekdays",
    "months",
    "months.read",
    "days",
    "date.format",
    "date.first",
    "time.is",
    "date.is",
    "year.is",
    "until.is",
    "until.today",
    "until.tomorrow",
    "about.moon",
    "leap.yes",
    "leap.no",
    "monthdays.is",
    "monthdays.february",
    "capital.is",
    "capital.of",
    "where.is",
    "where.city",
    "continents",
    "languages",
    "words.is",
    "words.means",
    "words.none",
    "name.told",
    "name.first",
    "name.is",
    "name.none",
    "age.told",
    "age.is",
    "age.none",
    "city.told",
    "city.is",
    "city.none",
    "job.told",
    "job.is",
    "job.none",
    "like.told",
    "like.is",
    "like.none",
    "dislike.told",
    "dislike.is",
    "dislike.none",
    "allergy.told",
    "allergy.is",
    "allergy.none",
    "other.told",
    "other.is",
    "other.none",
    "note.told",
    "all.is",
    "all.none",
    "all.labels",
    "forget.done",
    "coin.heads",
    "coin.tails",
    "dice.is",
    "random.is",
    "choose.is",
    "guess.start",
    "guess.low",
    "guess.high",
    "guess.won",
    "guess.range",
    "guess.quit",
    "riddle.start",
    "riddle.right",
    "riddle.wrong",
    "riddle.quit",
    "say.empty",
    "say.number",
    "say.question",
    "say.line",
    "say.foreign",
];

const COUNTRIES: &str = include_str!("../data/countries.txt");
const WORDS: &str = include_str!("../data/words.txt");
/// The columns of the two tables, in which `en` is only in that of words.
const COLUMNS: [&str; 7] = ["en", "ko", "es", "fr", "de", "ru", "ar"];

pub struct Pattern {
    pub re: Re,
    /// The pattern before its places were filled in.
    pub source: &'static str,
}

pub struct Country {
    pub name: &'static str,
    pub capital: &'static str,
    /// Its place in the pack's `continents`.
    pub continent: usize,
    pub name_re: Re,
    pub capital_re: Re,
}

/// A holiday: how it is written, its name, and when it is, as [`crate::modules::calendar`] reads it.
pub struct Holiday {
    pub re: Re,
    pub name: &'static str,
    pub rule: &'static str,
}

/// A unit's names in this language, by its key in [`crate::modules::units`].
pub struct UnitName {
    pub key: &'static str,
    pub pattern: String,
    pub shown: Option<&'static str>,
}

pub struct Riddle {
    pub question: &'static str,
    pub answer: &'static str,
    pub right: Re,
    pub why: &'static str,
}

pub struct Pack {
    pub script: Script,
    code: &'static str,
    patterns: HashMap<&'static str, Vec<Pattern>>,
    phrases: HashMap<&'static str, Vec<&'static str>>,
    /// Number words, and what each is worth.
    number: Vec<Re>,
    numbers: HashMap<String, u32>,
    /// Common first names.
    names: HashSet<String>,
    /// Changes to what a table's words are put into, such as `de le` to `du`.
    joins: Vec<(&'static str, &'static str)>,
    pub languages: Vec<(&'static str, Re, &'static str)>,
    pub months: Vec<Re>,
    /// The months as words of a line.
    pub months_in: Vec<Re>,
    pub days: Vec<(Re, i64)>,
    pub units: Vec<UnitName>,
    pub holidays: Vec<Holiday>,
    pub countries: Vec<Country>,
    pub riddles: Vec<Riddle>,
}

fn list(text: &'static str) -> impl Iterator<Item = &'static str> {
    text.split(';').map(str::trim).filter(|p| !p.is_empty())
}

fn parts<const N: usize>(text: &'static str) -> [&'static str; N] {
    let parts: Vec<&str> = text.split(" | ").map(str::trim).collect();
    parts.try_into().unwrap_or_else(|_| panic!("not {N} parts: {text}"))
}

impl Pack {
    /// Read a language. It comes with the program, so a mistake in it is a bug.
    pub fn new(code: &'static str, script: Script, file: &'static str, riddles: &'static str) -> Pack {
        let mut lines: Vec<(&'static str, &'static str)> = Vec::new();
        for line in data_lines(file) {
            let (key, value) = line.split_once(" = ").unwrap_or_else(|| panic!("{code}: not key = value: {line}"));
            lines.push((key.trim(), value.trim()));
        }
        let of = |key: &str| lines.iter().filter(|l| l.0 == key).map(|l| l.1).collect::<Vec<_>>();
        let fold = |text: &str| {
            assert!(!text.contains(r"\S") && !text.contains(r"\W") && !text.contains(r"\D") && !text.contains(r"\B"));
            fold(script, text)
        };
        // Korean puts its endings right after a word, and Arabic the article and short words before it.
        let word = |pattern: &str| match script {
            Script::Hangul => format!("(?:{pattern})"),
            Script::Arabic => format!(r"(?<!\w)(?:[بولف]?ال|لل|[بولف])?(?:{pattern})(?!\w)"),
            _ => format!(r"(?<!\w)(?:{pattern})(?!\w)"),
        };
        let languages: Vec<_> = of("languages").into_iter().flat_map(list).map(parts::<3>).collect();
        let months: Vec<String> = of("months.read").into_iter().flat_map(list).map(fold).collect();
        assert!(months.len() == 12, "{code}: months.read");
        let and = of("and").join("|");
        let places = [
            ("{n}", r"(\d+(?:\.\d+)?)".to_string()),
            ("{x}", r#"([^.,;:!?()"«»“”]{1,60}?)"#.into()),
            ("{w}", r#"["«»“”„]*([^?!"«»“”„.,]{1,30}?)["«»“”„]*"#.into()),
            ("{l}", format!("({})", languages.iter().map(|l| l[1]).collect::<Vec<_>>().join("|"))),
            ("{end}", format!("(?= *(?:[.,;:!?()]|$)| (?:{and}) )")),
            ("{d}", r"(?<!\d)(\d{1,2})".into()),
            ("{m}", {
                let names = any_of(months.iter().flat_map(|m| m.split('|')));
                if script == Script::Hangul {
                    format!("({names})")
                } else {
                    format!(r"({names})(?!\w)")
                }
            }),
            ("{y}", r"(\d{4})(?!\d)".into()),
        ];
        // Each alternative is a pattern of its own, so that its groups are always the first ones.
        let pattern = |source: &'static str| {
            let filled = places.iter().fold(source.to_string(), |p, (place, with)| p.replace(place, with));
            Pattern { re: Re::new(&fold(&filled)), source }
        };
        let extra = |key: &str| ["unit.", "holiday", "joins"].iter().any(|p| key.starts_with(p));
        for (key, _) in &lines {
            assert!(PATTERNS.contains(key) || PHRASES.contains(key) || extra(key), "{code}: unknown key {key}");
        }
        for key in PATTERNS.iter().chain(PHRASES) {
            assert!(!of(key).is_empty(), "{code}: no {key}");
        }
        let column = COLUMNS.iter().position(|c| *c == code).expect("a column");
        let country = |line: &'static str| {
            let row: [&str; 7] = parts(line);
            // Not the colon of a (?:…) in a pattern.
            let colon = row[column].match_indices(':').find(|(i, _)| !row[column][..*i].ends_with("(?"));
            let (name, capital) = colon.map(|(i, _)| (&row[column][..i], &row[column][i + 1..])).expect("name:capital");
            // A name may have its own pattern after ~.
            let forms = |text: &'static str| {
                let (name, own) = text.split_once('~').map_or((text, None), |(n, p)| (n, Some(p)));
                let pattern = own.map_or_else(|| stem(script, name), &fold);
                (name, Re::new(&word(&pattern)))
            };
            let ((name, name_re), (capital, capital_re)) = (forms(name), forms(capital));
            let continent = row[0].parse().expect("a continent");
            Country { name, capital, continent, name_re, capital_re }
        };
        let riddle = |line: &'static str| {
            let [question, answer, right, why] = parts(line);
            Riddle { question, answer, right: Re::new(&word(&fold(right))), why }
        };
        let day = |d: &'static str| {
            let (pattern, offset) = d.split_once('=').expect("days");
            (Re::new(&word(&fold(pattern))), offset.parse().expect("an offset"))
        };
        let worth = |n: &'static str| {
            let (word, worth) = n.split_once('=').expect("numbers");
            (fold(word).replace('-', " "), worth.parse().expect("a number"))
        };
        let numbers: Vec<(String, u32)> = of("numbers").into_iter().flat_map(list).map(worth).collect();
        let more = compounds(code, &numbers);
        // The longest first.
        let either = |words: &[(String, u32)]| {
            let mut words: Vec<&str> = words.iter().map(|w| w.0.as_str()).collect();
            words.sort_by_key(|w| std::cmp::Reverse(w.chars().count()));
            words.join("|")
        };
        // In Korean a particle may follow: 삼십이는.
        let after = if script == Script::Hangul { r"(?=(?:은|는|이|가|을|를|의|에|야)?(?!\w))" } else { r"(?!\w)" };
        Pack {
            script,
            code,
            patterns: PATTERNS.iter().map(|k| (*k, of(k).into_iter().flat_map(alternatives).map(pattern).collect())).collect(),
            phrases: PHRASES.iter().map(|k| (*k, of(k))).collect(),
            number: vec![
                Re::new(&format!(r"(?<!\w)(?:{}){after}", either(&more))),
                Re::new(&format!(r"(?<!\w)(?:{})(?!\w)", either(&numbers))),
            ],
            numbers: numbers.into_iter().chain(more).collect(),
            names: of("name.first").into_iter().flat_map(list).map(fold).collect(),
            joins: of("joins").into_iter().flat_map(|l| l.split(';')).map(|j| j.split_once("=>").expect("joins")).collect(),
            languages: languages.iter().map(|[code, p, shown]| (*code, Re::new(&fold(p)), *shown)).collect(),
            months_in: months
                .iter()
                .map(|m| Re::new(&if script == Script::Hangul { format!(r"(?<!\d){m}") } else { word(m) }))
                .collect(),
            months: months.iter().map(|m| Re::new(m)).collect(),
            days: of("days").into_iter().flat_map(list).map(day).collect(),
            units: lines
                .iter()
                .filter(|l| l.0.starts_with("unit.") && !PATTERNS.contains(&l.0) && !PHRASES.contains(&l.0))
                .map(|(key, value)| {
                    let (names, shown) = value.split_once(" | ").map_or((*value, None), |(n, s)| (n, Some(s)));
                    let prefix = if script == Script::Arabic { "(?:[بول]?ال|لل|[بول])?" } else { "" };
                    UnitName { key: &key["unit.".len()..], pattern: format!("{prefix}(?:{})", fold(names)), shown }
                })
                .collect(),
            holidays: of("holiday")
                .into_iter()
                .map(|line| {
                    let [pattern, name, rule] = parts(line);
                    Holiday { re: Re::new(&word(&fold(pattern))), name, rule }
                })
                .collect(),
            countries: data_lines(COUNTRIES).map(country).collect(),
            riddles: data_lines(riddles).map(riddle).collect(),
        }
    }

    pub fn patterns(&self, key: &str) -> &[Pattern] {
        self.patterns.get(key).unwrap_or_else(|| panic!("no pattern {key}"))
    }

    /// The first match of a key's patterns.
    pub fn find(&self, key: &str, text: &str) -> Option<Caps> {
        self.patterns(key).iter().find_map(|p| p.re.search(text))
    }

    pub fn has(&self, key: &str, text: &str) -> bool {
        self.patterns(key).iter().any(|p| p.re.is_match(text))
    }

    /// Every match of a key's patterns replaced.
    pub fn replace(&self, key: &str, text: &str, with: &str) -> String {
        self.patterns(key).iter().fold(text.into(), |t, p| p.re.replace(&t, |_| with.into()))
    }

    /// Whether this is a common first name. A Korean one may have the surname before it.
    pub fn is_name(&self, word: &str) -> bool {
        let given = || word.char_indices().nth(1).map(|(i, _)| &word[i..]);
        self.names.contains(word) || self.script == Script::Hangul && given().is_some_and(|g| self.names.contains(g))
    }

    pub fn phrases(&self, key: &str) -> &[&'static str] {
        self.phrases.get(key).unwrap_or_else(|| panic!("no phrase {key}"))
    }

    /// The key's only phrase.
    pub fn say(&self, key: &str) -> &'static str {
        self.phrases(key)[0]
    }

    /// One of the key's phrases, with its places filled in.
    pub fn tell(&self, turn: &Turn, key: &str, with: &[(&str, &str)]) -> String {
        let phrase = pick(self.phrases(key), turn.memory);
        let filled = with.iter().fold(phrase.to_string(), |p, (place, value)| p.replace(&format!("{{{place}}}"), value));
        let filled = if self.script == Script::Hangul { particles(&filled) } else { filled };
        sentence(&self.join(&filled))
    }

    pub fn list(&self, key: &str) -> Vec<&'static str> {
        self.phrases(key).iter().flat_map(|p| list(p)).collect()
    }

    fn join(&self, text: &str) -> String {
        let join = |text: String, (from, to): &(&str, &str)| {
            let (mut out, mut rest) = (String::new(), text.as_str());
            while let Some(at) = rest.find(from) {
                let inside = rest[..at].chars().next_back().is_some_and(char::is_alphabetic);
                out = out + &rest[..at] + if inside { from } else { to };
                rest = &rest[at + from.len()..];
            }
            out + rest
        };
        self.joins.iter().fold(text.into(), join)
    }

    /// What stands between a thing and what is said of it.
    pub fn colon(&self) -> &'static str {
        if self.code == "fr" {
            " : "
        } else {
            ": "
        }
    }

    pub fn commas(&self, things: &[String]) -> String {
        things.join(if self.script == Script::Arabic { "، " } else { ", " })
    }

    fn comma(&self) -> bool {
        matches!(self.code, "es" | "fr" | "de" | "ru")
    }

    /// A number as the language writes it.
    pub fn number(&self, n: &Number) -> String {
        let shown = show(n, "≈ ");
        if self.comma() {
            shown.replace('.', ",")
        } else {
            shown
        }
    }

    /// The line with its numbers in figures, a point before their decimals and nothing between their
    /// thousands: `1.250,5` is 1250.5 in Spanish.
    pub fn figures(&self, text: &str) -> String {
        let plain = |s: &str| s.chars().filter(char::is_ascii_digit).collect::<String>();
        let text = if self.comma() {
            let text = re!(r"(?<![\d.,])[1-9]\d{0,2}(?:(?:\.\d{3})+|(?: \d{3})+)(?![\d.])").replace(text, |m| plain(m.text()));
            re!(r"(?<![\d,.])(\d+),(\d+)(?![\d,])").replace(&text, |m| format!("{}.{}", m.str(1), m.str(2)))
        } else {
            re!(r"(?<![\d.,])[1-9]\d{0,2}(?:,\d{3})+(?![\d,])").replace(text, |m| plain(m.text()))
        };
        self.number.iter().fold(text, |t, words| words.replace(&t, |m| self.numbers[m.text()].to_string()))
    }

    /// The line's words without politeness at either end.
    pub fn core(&self, text: &str) -> String {
        let all = bare(text);
        let mut core = all.clone();
        for p in self.patterns("polite") {
            for m in p.re.find_all(&core.clone()).into_iter().rev() {
                let chars: Vec<char> = core.chars().collect();
                if m.start == 0 || m.end == chars.len() {
                    core = chars[..m.start].iter().chain(&chars[m.end..]).collect::<String>().trim().into();
                }
            }
        }
        if core.is_empty() {
            all
        } else {
            core
        }
    }

    pub fn is_question(&self, text: &str) -> bool {
        text.contains('?') || self.has("question", &bare(text))
    }

    /// A part of the line as the user wrote it.
    pub fn original(&self, turn: &Turn, part: &str) -> String {
        original(self.script, &turn.raw, part.trim())
    }

    /// The table of words: each row with this language's column and all of them.
    pub fn words(&self) -> impl Iterator<Item = (&'static str, [&'static str; 7])> {
        let column = COLUMNS.iter().position(|c| *c == self.code).expect("a column");
        data_lines(WORDS).map(parts::<7>).map(move |row| (row[column], row))
    }

    pub fn column(&self, language: &str) -> Option<usize> {
        COLUMNS.iter().position(|c| *c == language)
    }

    pub fn fold(&self, text: &str) -> String {
        fold(self.script, text)
    }
}

/// The numbers of two words, such as 32, out of those for 2 and 30. All are folded.
fn compounds(code: &str, numbers: &[(String, u32)]) -> Vec<(String, u32)> {
    let one: &[&str] = match code {
        "es" => &["uno", "un", "una"],
        "fr" => &["un", "une"],
        "de" => &["ein"],
        "ru" => &["одна"],
        _ => &[],
    };
    let words = |from: u32, to: u32| numbers.iter().filter(move |n| (from..=to).contains(&n.1)).map(|(w, n)| (w.as_str(), *n));
    let ones: Vec<(&str, u32)> = words(1, 9).chain(one.iter().map(|w| (*w, 1))).collect();
    let mut tens: Vec<(&str, u32)> = words(20, 90).filter(|t| t.1 % 10 == 0).collect();
    let mut out = Vec::new();
    match code {
        "ko" => {
            for (ten, t) in ones.iter().filter(|o| o.1 > 1).copied().chain([("", 1)]) {
                out.push((format!("{ten}십"), t * 10));
                out.extend(ones.iter().map(|(one, o)| (format!("{ten}십{one}"), t * 10 + o)));
            }
            // The other set of numbers, which ages are told in: 스물아홉. 열 alone is also a fever.
            const ONES: [&str; 13] = ["하나", "한", "둘", "두", "셋", "세", "넷", "네", "다섯", "여섯", "일곱", "여덟", "아홉"];
            const TENS: [&str; 9] = ["열", "스물", "서른", "마흔", "쉰", "예순", "일흔", "여든", "아흔"];
            for (ten, t) in TENS.iter().zip((10..).step_by(10)) {
                let worth = [1, 1, 2, 2, 3, 3, 4, 4, 5, 6, 7, 8, 9];
                out.extend(ONES.iter().zip(worth).map(|(one, o)| (format!("{ten}{one}"), t + o)));
                if t > 10 {
                    out.push((ten.to_string(), t));
                }
            }
            out.push(("스무".into(), 20));
            return out;
        }
        "es" => out.extend(ones.iter().map(|(one, o)| (format!("veinti{one}"), 20 + o))),
        "fr" => {
            // 71 is sixty and eleven, and 97 four twenties and seventeen.
            let teens: Vec<(&str, u32)> = words(10, 19).collect();
            for (word, base) in [("soixante", 60), ("quatre vingt", 80)] {
                out.extend(teens.iter().flat_map(|(teen, n)| ["", "et "].map(|and| (format!("{word} {and}{teen}"), base + n))));
            }
            out.push(("quatre vingts".into(), 80));
            out.push(("quatre vingt".into(), 80));
            tens.push(("quatre vingt", 80));
        }
        _ => {}
    }
    for (ten, t) in tens {
        for (one, o) in &ones {
            let words = match code {
                "es" => vec![format!("{ten} y {one}")],
                "fr" => vec![format!("{ten} {one}"), format!("{ten} et {one}")],
                "de" => vec![format!("{one}und{ten}")],
                "ar" => vec![format!("{one} و{ten}")],
                _ => vec![format!("{ten} {one}")],
            };
            out.extend(words.into_iter().map(|w| (w, t + o)));
        }
    }
    out
}

/// The alternatives of a pattern that are not inside a group.
fn alternatives(pattern: &'static str) -> Vec<&'static str> {
    let (mut out, mut from, mut depth, mut escaped) = (Vec::new(), 0, 0, false);
    for (i, c) in pattern.char_indices() {
        match c {
            _ if escaped => escaped = false,
            '\\' => escaped = true,
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            '|' if depth == 0 => {
                out.push(&pattern[from..i]);
                from = i + 1;
            }
            _ => {}
        }
    }
    out.push(&pattern[from..]);
    out
}

/// The Korean particles that depend on how the word before them ends, written with both forms: 은(는).
fn particles(text: &str) -> String {
    const FORMS: [(&str, &str, &str); 8] = [
        ("은(는)", "은", "는"),
        ("이(가)", "이", "가"),
        ("을(를)", "을", "를"),
        ("(으)로", "으로", "로"),
        ("(이)에요", "이에요", "예요"),
        ("(이)었", "이었", "였"),
        ("(이)시", "이시", "시"),
        ("(이)라", "이라", "라"),
    ];
    let mut out = String::new();
    let mut rest = text;
    while let Some(c) = rest.chars().next() {
        if let Some((form, closed, open)) = FORMS.iter().find(|f| rest.starts_with(f.0)) {
            let last = out.chars().rev().find(|c| c.is_alphanumeric()).unwrap_or('가');
            let ending = match last {
                '가'..='힣' => (last as u32 - '가' as u32) % 28,
                // As they are read: 영, 일, 삼, 육, 칠, 팔.
                '0' | '3' | '6' => 1,
                '1' | '7' | '8' => 8,
                'l' => 8,
                'b' | 'c' | 'k' | 'm' | 'n' | 'p' | 't' => 1,
                _ => 0,
            };
            // After ㄹ it is 로 as after a vowel.
            let is_open = ending == 0 || ending == 8 && *form == "(으)로";
            out += if is_open { open } else { closed };
            rest = &rest[form.len()..];
        } else {
            out.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    out
}

/// A name from a table in all its cases. In Russian the ending of each word is left open.
fn stem(script: Script, name: &str) -> String {
    let name = fold(script, name);
    match script {
        Script::Cyrillic => {
            let word = |w: &str| {
                let stem = w.trim_end_matches(['а', 'я', 'ы', 'и', 'й', 'ь', 'о', 'е']);
                if stem.chars().count() < 3 || stem.len() == w.len() && w.chars().count() < 4 {
                    w.to_string()
                } else {
                    format!(r"{stem}[а-я]{{0,3}}")
                }
            };
            name.split(' ').map(word).collect::<Vec<_>>().join(" ")
        }
        // The article is part of the name as it is shown, but not of every question.
        Script::Latin | Script::German => re!(r"^(?:la|le|les|l|el|los|die|der|das) ").remove(&name),
        Script::Arabic => name.strip_prefix("ال").map(String::from).unwrap_or(name),
        Script::Hangul => name,
    }
}

/// A number as `{n}` matches it.
pub fn read(text: &str) -> Number {
    decimal(text).unwrap_or_else(|| rules::number::int(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn particles_follow_the_sound_before_them() {
        for (text, want) in [
            ("페루은(는) 남아메리카에", "페루는 남아메리카에"),
            ("일본은(는) 아시아에", "일본은 아시아에"),
            ("\"dog\"(이)에요", "\"dog\"예요"),
            ("답은 63(이)었어요", "답은 63이었어요"),
            ("서울(으)로, 부산(으)로", "서울로, 부산으로"),
        ] {
            assert_eq!(particles(text), want);
        }
    }

    #[test]
    fn numbers_of_two_words() {
        let numbers = [("deux", 2), ("sept", 7), ("dix", 10), ("onze", 11), ("dix sept", 17), ("vingt", 20), ("soixante", 60)];
        let made = compounds("fr", &numbers.map(|(w, n)| (w.to_string(), n)));
        for (words, n) in [
            ("vingt et un", 21),
            ("vingt deux", 22),
            ("soixante dix sept", 77),
            ("soixante et onze", 71),
            ("quatre vingts", 80),
            ("quatre vingt dix", 90),
            ("quatre vingt dix sept", 97),
        ] {
            assert!(made.contains(&(words.to_string(), n)), "{words}");
        }
    }

    #[test]
    fn alternatives_are_split_only_outside_groups() {
        assert_eq!(alternatives(r"a(?:b|c)|[|]\||d"), ["a(?:b|c)", r"[|]\|", "d"]);
    }
}
