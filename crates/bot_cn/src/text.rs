//! Reading a line: width, traditional characters and politeness.

use std::collections::HashMap;
use std::sync::LazyLock;

pub use rules::text::data_lines;
use rules::text::one_width;

/// The Chinese characters, as a piece of a character class.
const CJK: &str = r"\u3400-\u4dbf\u4e00-\u9fff";

/// Traditional characters and their simplified forms.
static SIMPLE: LazyLock<HashMap<char, char>> = LazyLock::new(|| {
    let pairs = data_lines(include_str!("../data/t2s.txt")).flat_map(str::split_whitespace);
    let mut table: HashMap<char, char> = pairs
        .filter_map(|pair| {
            let mut chars = pair.chars();
            Some((chars.next()?, chars.next()?))
        })
        .collect();
    // 著 stays for 著名 and 著作; `simplify` sees to 「看著」.
    table.extend([('妳', '你'), ('乾', '干'), ('著', '著')]);
    table
});

/// Traditional to simplified, character by character. 乾隆 and 乾坤 keep their 乾.
fn simplify(text: &str) -> String {
    let kept = re!("乾(?=[隆坤])").replace(text, |_| "\u{e000}".into());
    let simple: String = kept.chars().map(|c| *SIMPLE.get(&c).unwrap_or(&c)).collect();
    re!("(?<=[看听走跑坐站躺睡等拿带抱跟想笑哭忙活开穿戴住吃喝活对接沿顺随朝向])著(?![名作])")
        .replace(&simple, |_| "着".into())
        .replace('\u{e000}', "乾")
}

/// One form for full and half width, case, and traditional characters. Spaces beside Chinese go;
/// punctuation stays.
pub fn normalize(text: &str) -> String {
    let text = re!(r"\s+").replace(&simplify(&one_width(text)).to_lowercase(), |_| " ".into());
    re!("(?<=[%s,。?!、;:]) | (?=[%s,。?!、;:])", CJK, CJK).remove(text.trim())
}

/// The words alone, without punctuation and spaces.
pub fn bare(text: &str) -> String {
    re!(r"[^\w+%.#-]|_").remove(text)
}

/// Also without the polite opening and the particles at the end, to match whole sentences.
pub fn core(text: &str) -> String {
    let bare = bare(text);
    let opened = re!("^(?:请问一下|请问|问一下|问下|我想问一下|我想问问|我想问|想问一下|想问|我想知道|你知道|你知不知道|知道|\
         能不能告诉我|可以告诉我|能告诉我|告诉我|麻烦你?|不好意思|对了|话说|诶|哎|欸|嗯+|呃+|额+|那个|pybot|rustbot)+(?=.)")
    .remove(&bare);
    let stripped = re!("(?<=.)[啊呀呢吧嘛哦哈啦哇喔噢耶呗哟哒~]+$").remove(&opened);
    if stripped.is_empty() {
        bare
    } else {
        stripped
    }
}

pub fn is_question(text: &str) -> bool {
    re!("[?]|吗|什么|啥|怎么|怎样|如何|为何|哪|谁|几[个号点岁天年月]|多少|多久|多大|多高|多远|\
         是不是|能不能|可不可以|要不要|会不会|有没有|好不好|行不行|咋|呢$")
    .is_match(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_and_traditional_characters_are_evened_out() {
        assert_eq!(normalize("請問臺灣的首府　在哪？"), "请问台湾的首府在哪?");
        assert_eq!(normalize("１＋２"), "1+2");
        assert_eq!(normalize("乾隆"), "乾隆");
    }
}
