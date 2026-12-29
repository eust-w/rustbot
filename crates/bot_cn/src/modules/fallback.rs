//! When nothing else has an answer: say so, or go along with what the user is telling.

use crate::runtime::{pick, Replies, Reply, Turn};

/// 「我觉得你很好」 becomes 「你觉得我很好」.
fn mirror(text: &str) -> String {
    re!("我们|你们|咱们|我|你").replace(text, |m| {
        let other = match m.text() {
            "我们" => "你们",
            "你们" => "我们",
            "我" => "你",
            "你" => "我",
            other => other,
        };
        other.into()
    })
}

/// An honest answer to a question the rules do not cover.
fn unknown(turn: &Turn) -> Option<Reply> {
    let text = &turn.core;
    let one_of = |score, options: &[&str]| Some(Reply::new(score, pick(options, turn.memory)));
    let what = re!("(?:什么是|啥是|什么叫)(.{1,12})|(.{1,12}?)(?:是什么意思|是啥意思|是什么东西|是什么|是啥|是谁)");
    if let Some(m) = what.full(text) {
        let thing = mirror(m.either(1, 2));
        let options = [
            format!("「{thing}」不在我的知识表里，我不想瞎编。你可以跟我说说它，或者问我生活常识、地理、诗词、日期和计算。"),
            format!("我不知道「{thing}」。我是靠规则答话的，表里没有的就只能说不知道。"),
        ];
        return Some(Reply::new(40, pick(&options, turn.memory)));
    }
    if re!("为什么|为啥|为何").is_match(text) {
        return one_of(
            35,
            &["这个「为什么」我答不上来，规则里没有写到。你自己是怎么想的？", "好问题，可惜我不知道原因，不想随便编一个给你。"],
        );
    }
    if re!("怎么|如何|咋|怎样").is_match(text) {
        return one_of(
            35,
            &[
                "这件事的做法我没有把握。说具体一点，比如东西的名字和现在的情况，我再找找看有没有能用的。",
                "这个我还不会。做饭、清洁、收纳、睡眠、理财这些日常问题我知道一些，可以换个说法试试。",
            ],
        );
    }
    if re!("推荐|哪个好|选哪|要不要|该不该|好不好").is_match(text) {
        return one_of(
            35,
            &[
                "这得看你最在意什么：价格、时间，还是省心？先说一条，我陪你理一理。",
                "先把两边最大的好处和最坏的结果各写一条，往往就看出来倾向了。你现在更偏哪边？",
            ],
        );
    }
    if turn.question {
        return one_of(
            30,
            &[
                "这个我不知道。我只会规则里写过的东西，不想糊弄你。",
                "没查到，我的规则里没有这条。换个问法也许我能认出来。",
                "这个问题超出我的表了。你可以输入「你会什么」看看我能答哪些。",
            ],
        );
    }
    None
}

pub fn respond(turn: &mut Turn) -> Replies {
    let one_of = |score, options: &[&str]| Reply::new(score, pick(options, turn.memory));
    if !turn.has(re!(r"\w")) {
        if !turn.raw.trim().is_empty() && re!(r"[^\s\w.,!?。，！？…~]").is_match(&turn.raw) {
            return one_of(20, &["收到你的表情了。想聊点什么？", "这个表情我看到了，今天心情怎么样？"]).only();
        }
        return one_of(20, &["我在呢，想聊什么？", "嗯？你说，我听着。", "不着急，想到什么说什么。"]).only();
    }
    if re!(r"[\d.\-+*/()=:,零一二三四五六七八九十百千万亿]+").full(&turn.n).is_some() {
        return Reply::new(20, "看到了一串数字或符号。想算什么的话，写成「3+5」或者「三斤等于多少克」这样，我来算。").only();
    }
    let mut found: Vec<Reply> = unknown(turn).into_iter().collect();
    if turn.whole(re!("(?:你)?(?:刚才|刚刚|上一句)?(?:说(?:的)?(?:是)?(?:什么|啥))(?:来着)?")) {
        if let Some(last) = turn.memory.turns.last() {
            return Reply::new(120, format!("我上一句说的是：{}", last.bot)).only();
        }
    }
    if turn.question {
        return Ok(found);
    }
    let short = if turn.core.chars().count() <= 16 { turn.core.as_str() } else { "" };
    if let Some(m) = re!("我(?:觉得|感觉|认为)(.{2,14})").full(short) {
        found.push(Reply::new(30, format!("是什么让你觉得{}？", mirror(m.str(1)))));
    } else if let Some(m) = re!("我(?:想要|想|打算|准备|计划)(.{2,14})").full(short) {
        let plan = mirror(m.str(1));
        let options = [format!("{plan}，听起来不错。第一步打算怎么开始？"), format!("怎么想到要{plan}的？")];
        found.push(Reply::new(30, pick(&options, turn.memory)));
    } else if re!("我(?:今天|昨天|刚才|刚刚|刚|最近|上周|早上|晚上)(.{2,14})").full(short).is_some() {
        found.push(one_of(28, &["后来呢？感觉怎么样？", "说说看，过程顺利吗？", "原来如此，你自己满意吗？"]));
    }
    found.push(one_of(
        10,
        &[
            "嗯，我听着呢，再多说一点？",
            "明白。这件事里你最在意的是哪一点？",
            "原来是这样。后来怎么样了？",
            "听到了。你希望我帮你想办法，还是就听你说说？",
            "有意思，展开讲讲？",
        ],
    ));
    Ok(found)
}
