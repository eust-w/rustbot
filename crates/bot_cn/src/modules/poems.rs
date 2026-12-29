//! Classical poems: reciting them, their authors, and the line before or after.

use std::sync::LazyLock;

use crate::random;
use crate::re::Re;
use crate::runtime::{Replies, Reply, Turn};
use crate::text::{bare, data_lines, normalize};

struct Poem {
    title: &'static str,
    /// The title normalized, and also without punctuation.
    plain: String,
    bare: String,
    author: &'static str,
    era: &'static str,
    text: String,
    /// Each line, and as [`normalize`] leaves it.
    lines: Vec<(&'static str, String)>,
}

impl Poem {
    fn sign(&self) -> String {
        if self.author.ends_with("民歌") {
            format!("《{}》，{}", self.title, self.author)
        } else {
            format!("《{}》，{}·{}", self.title, self.era, self.author)
        }
    }

    fn recite(&self, score: i64) -> Reply {
        Reply::new(score, format!("{}：{}", self.sign(), self.text))
    }
}

static POEMS: LazyLock<Vec<Poem>> = LazyLock::new(|| {
    let read = |line: &'static str| {
        let mut parts = line.split('|');
        let mut next = || parts.next().unwrap_or_else(|| panic!("poems.txt: {line}"));
        let (title, author, era, text) = (next(), next(), next(), next());
        let plain = normalize(title);
        let lines = text.split([',', '。']).filter(|l| !l.is_empty()).map(|l| (l, normalize(l))).collect();
        Poem { title, bare: bare(&plain), plain, author, era, text: text.replace(',', "，"), lines }
    };
    data_lines(include_str!("../../data/poems.txt")).map(read).collect()
});

/// The longest line of a poem in the text: the poem, the line's place in it, and the line.
fn find_line(text: &str) -> Option<(&'static Poem, usize, &'static str)> {
    let mut best: Option<(&Poem, usize, &str)> = None;
    for poem in POEMS.iter() {
        for (i, (_, line)) in poem.lines.iter().enumerate() {
            let n = line.chars().count();
            if n >= 3 && text.contains(line) && best.is_none_or(|b| n > b.2.chars().count()) {
                best = Some((poem, i, line));
            }
        }
    }
    best
}

fn about_line(text: &str, poem: &Poem, index: usize, line: &str) -> Option<Reply> {
    let reply = |text: String| Some(Reply::new(480, text).poem(poem.title));
    let sign = poem.sign();
    if re!("上一句|上句|前一句|前面一句|前句").is_match(text) {
        return reply(match index {
            0 => format!("这已经是第一句了，出自{sign}。"),
            i => format!("上一句是「{}」，出自{sign}。", poem.lines[i - 1].0),
        });
    }
    if re!("谁写|作者|出自|哪首|谁的诗|什么诗|是谁").is_match(text) {
        return reply(format!("出自{sign}。"));
    }
    let rest = text.replace(line, "");
    let length = line.chars().count();
    let alone = length >= 5 && bare(&rest).chars().count() <= length + 2;
    if !alone && !re!("下一句|下句|后一句|后面|接").is_match(&rest) {
        return None;
    }
    // Of several lines said, go on from the last.
    let last = poem.lines.iter().rposition(|l| text.contains(&l.1)).unwrap_or(index);
    reply(match poem.lines.get(last + 1) {
        Some(next) => format!("{}。——{sign}", next.0),
        None => format!("这就是最后一句了，出自{sign}。"),
    })
}

fn by_title(turn: &Turn) -> Option<Reply> {
    let text = &turn.t;
    let wants = turn.has(re!("背|念|朗诵|全文|来一?首|写的是什么|怎么背|原文|内容"));
    let asks_author = turn.has(re!("谁写|作者|是谁的|谁的诗|哪个诗人"));
    let mut poems: Vec<&Poem> = POEMS.iter().filter(|p| text.contains(&p.bare)).collect();
    poems.sort_by_key(|p| std::cmp::Reverse(p.title.chars().count()));
    poems.into_iter().find_map(|poem| {
        let quoted = turn.n.contains(&format!("《{}", poem.plain));
        let long = poem.bare.chars().count() > 2;
        if asks_author && (quoted || long || text.contains(['诗', '写'])) {
            let dynasty = if "唐宋元明清".contains(poem.era) { "代" } else { "" };
            let reply = format!("《{}》是{}{dynasty}{}的作品。", poem.title, poem.era, poem.author);
            return Some(Reply::new(480, reply).poem(poem.title));
        }
        (wants || quoted || long && turn.core == poem.bare).then(|| poem.recite(475).poem(poem.title))
    })
}

fn by_author(text: &str) -> Option<Reply> {
    let author = POEMS.iter().map(|p| p.author).find(|a| text.contains(a))?;
    let asked = |p: &Re| p.is_match(text);
    if !asked(re!("诗|词|作品")) || !asked(re!("背|来|念|有哪些|推荐|一首|什么|写过")) {
        return None;
    }
    let mine: Vec<&Poem> = POEMS.iter().filter(|p| p.author == author).collect();
    if asked(re!("哪些|什么|写过")) {
        let titles: Vec<String> = mine.iter().map(|p| format!("《{}》", p.title)).collect();
        return Some(Reply::new(470, format!("我会背{author}的这几首：{}。想听哪首？", titles.join("、"))));
    }
    let poem = random::choice(&mine);
    Some(poem.recite(470).poem(poem.title))
}

pub fn respond(turn: &mut Turn) -> Replies {
    let text = turn.t.clone();
    let line = find_line(&text);
    if let Some(reply) = line.and_then(|(poem, i, line)| about_line(&text, poem, i, line)) {
        return reply.only();
    }
    if line.is_none() && turn.has(re!("的(?:上|下)一句")) {
        return Reply::new(455, format!("这句不在我背过的 {} 首诗词里，我不敢乱接。", POEMS.len())).only();
    }
    if let Some(reply) = by_title(turn).or_else(|| by_author(&text)) {
        return reply.only();
    }
    if turn.has(re!("(?:背|念|来|说|吟|朗诵)(?:一|两|几)?首?(?:古|唐|宋)?(?:诗|词)")) {
        let era = ["唐", "宋"].into_iter().find(|e| text.contains(e));
        let poems: Vec<&Poem> = POEMS.iter().filter(|p| era.is_none_or(|e| p.era == e)).collect();
        let poem = random::choice(&poems);
        return poem.recite(470).poem(poem.title).only();
    }
    if let Some(last) = turn.memory.poem.as_deref().and_then(|t| POEMS.iter().find(|p| p.title == t)) {
        if turn.whole(re!("(?:这首诗?|这)?(?:是)?(?:谁写的|作者是谁|谁的诗|作者)")) {
            return Reply::new(475, format!("是{}写的，{}。", last.author, last.sign())).only();
        }
        if turn.whole(re!("(?:全诗|全文|整首|完整的?|背全|整首背一下|全诗是什么)")) {
            return last.recite(475).only();
        }
    }
    Ok(vec![])
}
