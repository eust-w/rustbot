//! What a line asks to have looked up.

use rules::re;

use crate::code::{self, Code};

#[derive(Debug, Clone, PartialEq)]
pub enum Ask {
    /// To search for something, said in so many words.
    Search(String),
    Weather {
        /// Empty when none was said.
        place: String,
        day: usize,
    },
    /// What changes from day to day, which no rule can know.
    Live(String),
    Code(Code),
    Read(String),
    /// One of the addresses found last, from 1.
    Open(usize),
    /// The rest of the page read last.
    More,
    /// Whether it uses the network.
    Status,
}

/// An address in a line, whole. One without `https://` needs an ending that is no word or file.
pub fn address(text: &str) -> Option<String> {
    if let Some(m) = re!(r#"https?://[^\s<>"'，。！？、）」』】]+"#).search(text) {
        return Some(m.text().trim_end_matches(['.', ',', '!', '?', ')', ';', ':']).to_string());
    }
    let bare =
        re!(r"(?<![\w@.-])(?:[a-zA-Z0-9-]+\.)+(?:com|org|net|cn|io|dev|edu|gov|app|ai|wiki)(?:/[\w./?=&%#~+-]*)?(?![\w@])");
    bare.search(text).map(|m| format!("https://{}", m.text().trim_end_matches(['.', '?'])))
}

fn day(text: &str) -> usize {
    if re!("后天|day after tomorrow").is_match(text) {
        2
    } else if re!("明天|明日|tomorrow").is_match(text) {
        1
    } else {
        0
    }
}

fn weather(line: &str) -> Option<Ask> {
    let day = day(line);
    let place = if re!("天气|气温|下雨|下雪|多少度").is_match(line) {
        // What is left when everything that is not a place is taken out.
        // Without a question it is a remark: 「天气真好」.
        if !re!("怎么样|如何|怎样|吗|呢|多少|几度|[？?]|会|查|预报|告诉|(?:天气|气温)[。 ]*$").is_match(line)
            || re!("我|你|他|她").is_match(&re!("告诉我|帮我").remove(line))
        {
            return None;
        }
        let rest = re!("今天|明天|后天|现在|最近|这会儿|天气预报|天气|气温|怎么样|如何|怎样|会不会|会|下雨|下雪|多少度|几度|要带伞|是|有|吗|呢|的|啊|查一下|查查|查|帮我|请问|告诉我|看看|一下|，|。|？|\\?|！|\\s")
            .remove(line);
        rest.trim_end_matches('市').to_string()
    } else {
        let line = line.to_lowercase();
        if re!(r"^(?:what'?s|what is|how'?s|how is) the (?:weather|forecast)(?: like)?(?: today| tomorrow| now| right now)?\??$")
            .is_match(&line)
        {
            return Some(Ask::Weather { place: String::new(), day });
        }
        let m = re!(r"\b(?:weather|forecast|temperature|rain(?:ing)?|snow(?:ing)?)\b.*?\b(?:in|for|at)\s+([a-z][a-z .'-]+)")
            .search(&line)?;
        let rest = re!(r"\b(?:today|tomorrow|now|right now|the day after|this week|please|like)\b").remove(m.str(1));
        rest.trim_matches([' ', '.', '?', '-']).to_string()
    };
    // Any more than that is a sentence about the weather and no question on it.
    (place.chars().count() <= 25).then_some(Ask::Weather { place, day })
}

pub fn ask(text: &str) -> Option<Ask> {
    let line = text.trim();
    let lower = line.to_lowercase();
    if re!(r"^(?:你)?(?:现在)?(?:能|可以|会|是不是|有没有)?(?:联网|上网)(?:了)?(?:吗|嘛|么)?[？?]?$|^(?:are you|can you (?:go|get)) online\??$")
        .is_match(&lower)
    {
        return Some(Ask::Status);
    }
    if re!(r"^(?:继续|接着(?:看|读|念)|往下(?:看|读)|下一段|more|go on|continue|read on|next)[。.!！]?$").is_match(&lower)
    {
        return Some(Ask::More);
    }
    if let Some(m) = re!(r"^(?:打开|看看?|读(?:一下)?|点开)?第\s*([1-5一二三四五])\s*(?:个|条|篇)(?:结果|链接|网页)?$|^(?:open|read)\s+(?:number\s+|result\s+|#)?([1-5])$")
        .search(&lower)
    {
        let n = m.either(1, 2);
        let n = "一二三四五".chars().position(|c| n.starts_with(c)).map(|i| i + 1).or_else(|| n.parse().ok())?;
        return Some(Ask::Open(n));
    }
    if let Some(url) = address(line) {
        // An address among other things said may only be mentioned.
        let only = line.chars().count() <= url.chars().count() + 1;
        if only || re!("打开|看|读|访问|讲|写了|内容|总结|open|read|visit|what.*(?:say|about)|summar").is_match(&lower)
        {
            return Some(Ask::Read(url));
        }
    }
    if let Some(code) = code::ask(line) {
        return Some(Ask::Code(code));
    }
    let said = re!("^(?:请|麻烦|能不能|可以|能)?(?:你)?(?:帮我|给我|替我)?(?:上网|联网|在网上|去网上)?(?:再)?(?:搜索|搜一搜|搜一下|搜搜|搜|百度|谷歌|查一查|查一下|查查)(?:一下)?(?:关于)?[：: ]*(.{2,}?)[。？?！!吗]*$")
        .search(line)
        .or_else(|| re!(r"(?i)^(?:please |can you |could you )?(?:search(?: the web| online| the internet)?(?: for)?|google|look up|look for)\s+(.{2,}?)[.?!]*$").search(line));
    // 「查一下天气」 and the like are asked for what they are, not for the words.
    let wanted = said.map(|m| m.str(1).trim().to_string());
    if let Some(found) = weather(wanted.as_deref().unwrap_or(line)) {
        return Some(found);
    }
    if let Some(query) = wanted {
        return Some(Ask::Search(query));
    }
    let live = re!("(?:最新|今天|最近|今日)(?:的|有什么|有啥)?.{0,8}(?:新闻|消息|进展)|(?:股价|股票|汇率|金价|油价|币价|比分|票房)|(?:现在|今天|目前).{0,8}(?:多少钱|价格|什么价)")
        .is_match(line)
        || re!(r"\b(?:latest|today'?s|breaking)\b.*\b(?:news|score|price|rate)|\b(?:stock price|share price|exchange rate|bitcoin price|news (?:about|on))\b").is_match(&lower);
    // What came after the rules were written.
    let late = re!(r"(?<!\d)20(?:2[6-9]|[3-9]\d)(?!\d)").is_match(line)
        && re!("谁|冠军|夺冠|赢|结果|获奖|当选|上映|发布").is_match(line)
        || re!(r"(?<!\d)20(?:2[6-9]|[3-9]\d)(?!\d)").is_match(line)
            && re!(r"\b(?:who|won|wins?|winner|results?|elected|released?)\b").is_match(&lower);
    (live || late).then(|| Ask::Live(line.to_string()))
}

/// Whether a line may be sent without having been told to: only a question, and nothing of the user's own.
pub fn may_be_sent(text: &str, name: Option<&str>) -> bool {
    let long = text.chars().count();
    (2..=80).contains(&long)
        && !name.is_some_and(|n| text.to_lowercase().contains(&n.to_lowercase()))
        && !re!(r"[0-9][0-9 -]{5,}[0-9]|[\w.+-]+@[\w-]+\.\w").is_match(text)
        && !re!("我|咱|俺|私|僕|俺").is_match(text)
        && !re!(r"(?i)\b(?:i|i'm|i've|my|me|mine|we|our|us|mi|mis|yo|je|j'ai|mon|ma|mes|ich|mein|meine|mir|я|мой|моя|мне|меня)\b")
            .is_match(text)
        && !re!("나는|내가|제가|저는|내 |제 |أنا|لدي|عندي").is_match(text)
        && is_question(text)
}

fn is_question(text: &str) -> bool {
    text.contains(['?', '？', '؟'])
        || re!("什么|怎么|怎样|如何|为什么|为啥|谁|哪|几|多少|是啥|吗$|呢$|原理|区别|介绍|意思").is_match(text)
        || re!(r"(?i)^(?:what|who|whom|whose|when|where|why|how|which|is|are|was|were|does|do|did|can|tell me about|explain|describe|define)\b").is_match(text)
        || re!("何|誰|どこ|いつ|なぜ|どう|とは|ですか|教えて").is_match(text)
        || re!(r"(?i)^(?:qué|quién|cuándo|dónde|por qué|cómo|cuál|qui|que|quand|où|pourquoi|comment|quel|quelle|was|wer|wann|wo|warum|wie|welche|что|кто|когда|где|почему|как|какой)\b").is_match(text)
        || re!("무엇|뭐|누구|언제|어디|왜|어떻게|ما |من |متى|أين|لماذا|كيف").is_match(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn search(q: &str) -> Option<Ask> {
        Some(Ask::Search(q.into()))
    }

    fn weather(place: &str, day: usize) -> Option<Ask> {
        Some(Ask::Weather { place: place.into(), day })
    }

    #[test]
    fn what_is_to_be_looked_up_is_heard() {
        assert_eq!(ask("帮我搜一下黑洞"), search("黑洞"));
        assert_eq!(ask("搜索 tokio spawn 用法"), search("tokio spawn 用法"));
        assert_eq!(ask("Search for the Higgs boson."), search("the Higgs boson"));
        assert_eq!(ask("今天上海天气怎么样"), weather("上海", 0));
        assert_eq!(ask("明天北京市会下雨吗？"), weather("北京", 1));
        assert_eq!(ask("查一下杭州天气"), weather("杭州", 0));
        assert_eq!(ask("明天天气怎么样"), weather("", 1));
        assert_eq!(ask("What's the weather like today?"), weather("", 0));
        assert_eq!(ask("What's the weather in New York tomorrow?"), weather("new york", 1));
        assert_eq!(ask("打开 https://example.com/a。"), Some(Ask::Read("https://example.com/a".into())));
        assert_eq!(ask("rust-lang.org"), Some(Ask::Read("https://rust-lang.org".into())));
        assert_eq!(ask("打开第二条"), Some(Ask::Open(2)));
        assert_eq!(ask("open 3"), Some(Ask::Open(3)));
        assert_eq!(ask("继续"), Some(Ask::More));
        assert_eq!(ask("你能联网吗"), Some(Ask::Status));
        assert!(matches!(ask("最近有什么新闻"), Some(Ask::Live(_))));
        assert!(matches!(ask("who won the 2026 world cup"), Some(Ask::Live(_))));
        assert!(matches!(ask("苹果股价多少"), Some(Ask::Live(_))));
    }

    #[test]
    fn what_only_sounds_like_it_is_not() {
        for line in [
            "天气真好",
            "我不喜欢下雨天",
            "你喜欢下雨吗",
            "你好",
            "我在查字典",
            "I like google",
            "my mail is a@example.com",
            "3.14 是什么",
            "main.rs 是什么",
            "今天好累",
        ] {
            assert_eq!(ask(line), None, "{line}");
        }
    }

    #[test]
    fn what_is_the_users_own_is_not_sent() {
        for line in [
            "我得了什么病",
            "13800001111 是谁的电话",
            "谁是 a@b.com",
            "Who is my boss?",
            "小明是谁",
            "累",
            "今天好累",
            "¿Qué tengo yo?",
        ] {
            assert!(!may_be_sent(line, Some("小明")), "{line}");
        }
        for line in
            ["量子计算机的原理是什么", "What is the Higgs boson?", "who won the 2026 world cup", "¿Qué es el bosón de Higgs?"]
        {
            assert!(may_be_sent(line, Some("小明")), "{line}");
        }
    }
}
