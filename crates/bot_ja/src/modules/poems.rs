//! Haiku and tanka: reciting them, their poets, and how they go on.

use std::sync::LazyLock;

use crate::random;
use crate::runtime::{Replies, Reply, Turn};
use crate::text::{bare, data_lines, normalize};

struct Poem {
    author: &'static str,
    /// Where it is from: 俳句, 百人一首, 短歌.
    kind: &'static str,
    /// Its phrases, of 5 and 7 syllables.
    lines: Vec<&'static str>,
}

impl Poem {
    fn text(&self) -> String {
        self.lines.join(" ")
    }

    fn sign(&self) -> String {
        format!("（{}、{}）", self.author, self.kind)
    }
}

static POEMS: LazyLock<Vec<Poem>> = LazyLock::new(|| {
    let read = |line: &'static str| {
        let [author, kind, text] = line.split('|').collect::<Vec<_>>()[..] else { panic!("poems.txt: {line}") };
        Poem { author, kind, lines: text.split(' ').collect() }
    };
    data_lines(include_str!("../../data/poems.txt")).map(read).collect()
});

/// The poem a line quotes, and the last of its phrases that was said.
fn quoted(text: &str) -> Option<(&'static Poem, usize)> {
    POEMS.iter().find_map(|p| {
        let said = p.lines.iter().rposition(|l| l.chars().count() >= 3 && text.contains(&bare(&normalize(l))))?;
        Some((p, said))
    })
}

pub fn respond(turn: &mut Turn) -> Replies {
    let text = &turn.t;
    if let Some((poem, last)) = quoted(text) {
        let first = bare(poem.lines[0]);
        let phrases: String = poem.lines[..=last].iter().map(|l| bare(l)).collect();
        let alone = turn.core == phrases || turn.core == bare(poem.lines[last]) && last == 0;
        let reply = |text: String| Reply::new(570, text).poem(poem.lines[0]);
        if re!("誰|だれ|作者|詠んだ").is_match(text) {
            return reply(format!("{}の作です。{}{}", poem.author, poem.text(), poem.sign())).only();
        }
        if alone || re!("続き|つづき|下の句|次|全文|全部").is_match(text) {
            return reply(match poem.lines.get(last + 1..).unwrap_or_default() {
                [] => format!("これで全部です。{}", poem.sign()),
                rest => format!("「{}」と続きます。{}", rest.join(" "), poem.sign()),
            })
            .only();
        }
        if text.contains(&first) && turn.question {
            return reply(format!("{}{}", poem.text(), poem.sign())).only();
        }
        return Ok(vec![]);
    }
    let kind = [("百人一首", "百人一首"), ("俳句", "俳句"), ("短歌", "短歌"), ("和歌", "百人一首")]
        .into_iter()
        .find(|k| text.contains(k.0));
    let author = POEMS.iter().map(|p| p.author).find(|a| {
        // 芭蕉 is enough for 松尾芭蕉.
        let given: String = a.chars().skip(2).collect();
        text.contains(a) || given.chars().count() == 2 && text.contains(&given)
    });
    let wants =
        re!("教えて|詠んで|よんで|一つ|ひとつ|一句|言って|聞かせて|作って|お願い|おすすめ|知って|何か|作品|有名").is_match(text);
    if kind.is_some() && re!("作って").is_match(text) {
        return Reply::new(560, "自分で詠むのは苦手なので、覚えている名句なら。「俳句を教えて」と言ってください。").only();
    }
    if !wants && !(kind.is_some() && turn.core.chars().count() <= 4) || kind.is_none() && !re!("句|歌|作品").is_match(text) {
        return Ok(vec![]);
    }
    let fits = |p: &&Poem| kind.is_none_or(|k| p.kind == k.1) && author.is_none_or(|a| p.author == a);
    let mine: Vec<&Poem> = POEMS.iter().filter(fits).collect();
    if mine.is_empty() || kind.is_none() && author.is_none() {
        return Ok(vec![]);
    }
    let poem = random::choice(&mine);
    Reply::new(560, format!("{}{}", poem.text(), poem.sign())).poem(poem.lines[0]).only()
}
