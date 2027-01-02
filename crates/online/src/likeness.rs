//! How well a text answers a question, by the words they share.

use std::collections::HashSet;

use rules::re;

/// The words of a question that say what it is about: pairs of characters where words are not set apart.
pub fn words(text: &str) -> HashSet<String> {
    let text = topic(text).to_lowercase();
    let mut out = HashSet::new();
    for run in re!(r"[\u3040-\u30ff\u3400-\u9fff]+|[^\W_]+").find_all(&text) {
        let run: Vec<char> = run.text().chars().collect();
        if run[0] as u32 >= 0x3040 && run[0] as u32 <= 0x9fff {
            // A run of the one kind can go on with the other, as the pattern takes the first that fits.
            out.extend(run.windows(2).map(|w| w.iter().collect::<String>()));
            if run.len() == 1 {
                out.insert(run[0].to_string());
            }
        } else {
            out.insert(run.into_iter().collect());
        }
    }
    out
}

/// A question without the words that make it one.
pub fn topic(text: &str) -> String {
    let text = re!("是什么意思|是什么|什么是|是谁|怎么回事|怎么用|怎么|怎样|如何|为什么|为啥|什么|哪里|哪个|哪些|多少|请问|介绍一下|介绍|告诉我|到底|的|了|吗|呢|啊|吧|是|谁|とは|ですか|何|誰").replace(text, |_| " ".into());
    let text = re!(r"(?i)\b(?:what|who|whom|when|where|why|how|which|is|are|was|were|does|do|did|can|could|you|tell|me|about|explain|describe|define|the|a|an|of|in|on|to|for|and|or|it|its|there|please|es|el|la|los|las|qué|quién|cuál|un|una|de|del|le|les|des|du|est|qui|que|quel|quelle|der|die|das|ist|wer|ein|eine|что|такое|кто|это)\b").replace(&text, |_| " ".into());
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .trim_matches(['?', '？', '¿', '؟', '.', '。', '!', '！', ' '])
        .to_string()
}

/// The share of the words that a text has.
pub fn share(words: &HashSet<String>, text: &str) -> f32 {
    if words.is_empty() {
        return 0.0;
    }
    let text = text.to_lowercase();
    words.iter().filter(|w| text.contains(w.as_str())).count() as f32 / words.len() as f32
}

pub fn sentences(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for line in text.lines() {
        let mut rest = line.trim().to_string();
        while !rest.is_empty() {
            // Not after an initial or a number, such as 「J. Smith」 or 「No. 5」.
            let end = re!(r"[。！？؟]+[」”』）]*|(?<![A-Z])(?<!No)(?<!Dr)(?<!Mr)(?<!Ms)(?<!St)(?<!vs)[.!?]+[)”]*(?=\s+[^a-z\s])")
                .search(&rest)
                .map_or(rest.chars().count(), |m| m.end);
            out.push(rest.chars().take(end).collect::<String>().trim().to_string());
            rest = rest.chars().skip(end).collect::<String>().trim().to_string();
        }
    }
    out
}

/// A text up to some length, cut after a sentence if it can be.
pub fn start(text: &str, most: usize) -> String {
    let mut out = String::new();
    for sentence in sentences(text) {
        let (had, more) = (out.chars().count(), sentence.chars().count());
        if had > 0 && had + more > most {
            break;
        }
        if had > 0 && !sentence.starts_with(|c: char| c as u32 > 0x2e80) {
            out.push(' ');
        }
        out += &sentence;
    }
    if out.chars().count() > most + most / 2 {
        out = out.chars().take(most).collect::<String>() + "…";
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_question_is_about_its_other_words() {
        assert_eq!(topic("量子计算机的原理是什么"), "量子计算机 原理");
        assert_eq!(topic("What is the Higgs boson?"), "Higgs boson");
        assert_eq!(topic("¿Qué es el bosón de Higgs?"), "bosón Higgs");
        assert!(words("黑洞").contains("黑洞"));
    }

    #[test]
    fn sentences_end_where_they_do() {
        assert_eq!(sentences("J. Smith won. He left.\n第一句。第二句！").len(), 4);
        assert_eq!(start("一二三。四五六。七八九。", 8), "一二三。四五六。");
        assert!(start(&"长".repeat(900), 100).chars().count() <= 101);
    }
}
