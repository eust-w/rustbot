//! Code: how something is done from Stack Overflow, and programs and libraries from GitHub, crates.io and npm.

use std::sync::LazyLock;

use rules::re;
use rules::re::Re;
use serde_json::Value;

use crate::html::{clean, untagged};
use crate::likeness::{share, start, words};
use crate::net::{encode, url, Fail, Net};

#[derive(Debug, Clone, PartialEq)]
pub enum Code {
    /// How something is done in a language.
    How(String),
    /// Programs, in a language if one was said.
    Programs(String),
    /// Libraries for Rust and for JavaScript, which have a place of their own.
    Crates(String),
    Npm(String),
    /// Files with some words in them.
    Files(String),
}

/// How languages and tools are named in a line, and on the sites. Chinese sets no space beside them, and those
/// that are also plain words have to be written as the language is.
static LANGUAGES: LazyLock<Vec<(Re, &str)>> = LazyLock::new(|| {
    let plain = [
        ("rust", "rust"),
        ("python3?", "python"),
        ("typescript", "typescript"),
        (r"javascript|node\.?js", "javascript"),
        ("java", "java"),
        ("kotlin", "kotlin"),
        ("golang|go ?语言", "go"),
        (r"c\+\+|cpp", "c++"),
        ("c#", "c#"),
        ("c ?语言", "c"),
        ("php", "php"),
        ("bash|shell ?脚本|shell script", "bash"),
        ("sql|mysql", "sql"),
        ("css", "css"),
        ("html", "html"),
        ("git", "git"),
        ("docker", "docker"),
    ];
    let named = [
        ("Swift", "swift"),
        ("Ruby", "ruby"),
        ("Go", "go"),
        ("JS", "javascript"),
        ("in C", "c"),
        ("in go", "go"),
        ("in ruby", "ruby"),
    ];
    let plain = plain.iter().map(|(name, site)| (Re::new(&format!("(?i)(?<![a-z0-9.])(?:{name})(?![a-z0-9+#])")), *site));
    plain
        .chain(named.iter().map(|(name, site)| (Re::new(&format!("(?<![a-zA-Z0-9.])(?:{name})(?![a-zA-Z0-9+#])")), *site)))
        .collect()
});

pub fn language(text: &str) -> Option<&'static str> {
    LANGUAGES.iter().find(|(name, _)| name.is_match(text)).map(|(_, site)| *site)
}

/// What programmers ask about, for sites that are in English. Longer ones come first.
const TERMS: &[(&str, &str)] = &[
    ("去除空格", "trim whitespace"),
    ("去掉空格", "trim whitespace"),
    ("命令行参数", "command line arguments"),
    ("环境变量", "environment variable"),
    ("正则表达式", "regex"),
    ("面向对象", "object oriented"),
    ("列表推导", "list comprehension"),
    ("当前时间", "current time"),
    ("当前目录", "current directory"),
    ("合并冲突", "merge conflict"),
    ("生命周期", "lifetime"),
    ("字符串", "string"),
    ("哈希表", "hash map"),
    ("多线程", "multithreading"),
    ("数据库", "database"),
    ("迭代器", "iterator"),
    ("装饰器", "decorator"),
    ("所有权", "ownership"),
    ("二维数组", "2d array"),
    ("随机数", "random number"),
    ("爬虫", "web scraper"),
    ("聊天机器人", "chatbot"),
    ("机器人", "bot"),
    ("编辑器", "editor"),
    ("浏览器", "browser"),
    ("播放器", "player"),
    ("框架", "framework"),
    ("命令行", "command line"),
    ("终端", "terminal"),
    ("图像处理", "image processing"),
    ("图片", "image"),
    ("网页", "web page"),
    ("反转", "reverse"),
    ("倒序", "reverse"),
    ("翻转", "reverse"),
    ("排序", "sort"),
    ("去重", "remove duplicates"),
    ("拼接", "concatenate"),
    ("连接", "connect"),
    ("合并", "merge"),
    ("分割", "split"),
    ("拆分", "split"),
    ("替换", "replace"),
    ("查找", "find"),
    ("删除", "delete"),
    ("添加", "add"),
    ("插入", "insert"),
    ("遍历", "iterate"),
    ("循环", "loop"),
    ("转换成", "convert to"),
    ("转成", "convert to"),
    ("转为", "convert to"),
    ("转换", "convert"),
    ("解析", "parse"),
    ("读取", "read"),
    ("读", "read"),
    ("写入", "write"),
    ("保存", "save"),
    ("打开", "open"),
    ("下载", "download"),
    ("上传", "upload"),
    ("发送", "send"),
    ("请求", "request"),
    ("撤销", "undo"),
    ("回滚", "revert"),
    ("提交", "commit"),
    ("分支", "branch"),
    ("切换", "switch"),
    ("复制", "copy"),
    ("安装", "install"),
    ("升级", "upgrade"),
    ("居中", "center"),
    ("文件夹", "directory"),
    ("目录", "directory"),
    ("文件", "file"),
    ("数组", "array"),
    ("列表", "list"),
    ("字典", "dictionary"),
    ("集合", "set"),
    ("整数", "integer"),
    ("数字", "number"),
    ("浮点数", "float"),
    ("日期", "date"),
    ("时间", "time"),
    ("函数", "function"),
    ("闭包", "closure"),
    ("类", "class"),
    ("对象", "object"),
    ("接口", "interface"),
    ("继承", "inheritance"),
    ("指针", "pointer"),
    ("引用", "reference"),
    ("借用", "borrow"),
    ("变量", "variable"),
    ("异步", "async"),
    ("并发", "concurrency"),
    ("线程", "thread"),
    ("进程", "process"),
    ("异常", "exception"),
    ("错误", "error"),
    ("报错", "error"),
    ("日志", "logging"),
    ("测试", "test"),
    ("调试", "debug"),
    ("性能", "performance"),
    ("内存", "memory"),
    ("加密", "encryption"),
    ("哈希", "hash"),
    ("缓存", "cache"),
    ("编译", "compile"),
    ("打印", "print"),
    ("输出", "print"),
    ("输入", "input"),
    ("长度", "length"),
    ("大写", "uppercase"),
    ("小写", "lowercase"),
    ("空格", "space"),
    ("换行", "newline"),
    ("行", "line"),
    ("容器", "container"),
    ("镜像", "image"),
    ("游戏", "game"),
    ("音乐", "music"),
    ("视频", "video"),
    ("搜索", "search"),
    ("库", ""),
    ("包", ""),
    ("代码", ""),
    ("写", "write"),
];

/// A question for a site in English. Chinese that is not in the list is left out.
fn english(text: &str) -> String {
    let mut text = text.to_string();
    for (zh, en) in TERMS {
        text = text.replace(zh, &format!(" {en} "));
    }
    let text = re!(r"[\u3000-\u9fff\uff00-\uffef]+").replace(&text, |_| " ".into());
    let text =
        re!(r"(?i)\b(?:how|do|does|can|could|should|i|you|to|a|an|the|is|what|way|best|in|with|using|please|for|of|my)\b|[?!]")
            .replace(&text, |_| " ".into());
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

pub fn ask(line: &str) -> Option<Code> {
    let line = line.trim().trim_end_matches(['?', '？', '。', '.', '!', '！', '吗']).trim();
    let some = |m: String| Some(m.trim().to_string()).filter(|m| !m.is_empty());
    const FIND: &str = "^(?:请|麻烦)?(?:帮我|给我)?(?:搜索|搜一下|搜搜|搜|查一下|查找|查|找一下|找找|找个|找一个|找|推荐一个|推荐个|推荐几个|推荐|有没有|有什么|(?:在|上|去) ?(?:github|GitHub|Github) ?上?(?:面)?(?:搜索|搜一下|搜|找))(?:一下)?";
    if let Some(m) = re!("(?:%s)?(?:在)?(?:代码|源码|源代码)(?:里|中)?(?:搜索|搜|找)?(?:的)?[：: ]+(.+)$", FIND).search(line)
    {
        return some(m.str(1).into()).map(Code::Files);
    }
    if let Some(m) =
        re!(r"(?i)^(?:please )?(?:search|find|grep)(?: for)? (?:the )?(?:source )?code(?: for| with| on github)*:? (.+)$")
            .search(line)
    {
        return some(m.str(1).into()).map(Code::Files);
    }
    let lower = line.to_lowercase();
    let find = re!(FIND).is_match(line)
        || re!(r"^(?:please |can you )?(?:search|find|look|recommend|suggest|is there|are there|any)\b").is_match(&lower);
    let library = re!("库$|包$|librar|package").is_match(&lower);
    let about = || {
        let text = re!(FIND).remove(line);
        let text = re!(r"(?i)^(?:please |can you )?(?:search|find|look|recommend|suggest|is there|are there|any)(?: for| me)*\b")
            .remove(&text);
        re!(r"(?i)(?:在|上|去)?(?:github|npm|crates\.io|crates?|stack ?overflow)(?:上|里)?|开源的?|项目|仓库|好用的|能|用来|一个|几个|\b(?:on|libraries|library|packages?|repos(?:itory|itories)?|projects?|open[- ]source)\b|的")
            .replace(&text, |_| " ".into())
    };
    if find && re!(r"(?i)stack ?overflow").is_match(line) {
        return some(about()).map(Code::How);
    }
    if find && (lower.contains("npm") || library && matches!(language(line), Some("javascript" | "typescript"))) {
        return some(about()).map(Code::Npm);
    }
    if find && (re!(r"crates?(?![a-z])").is_match(&lower) || library && language(line) == Some("rust")) {
        return some(about()).map(Code::Crates);
    }
    if find && re!(r"(?i)github|开源|open[- ]source|(?:项目|仓库)$|\brepo").is_match(line)
        || language(line).is_some() && find && library
    {
        return some(about()).map(Code::Programs);
    }
    let how = re!("怎么|如何|怎样|报错|用法|写法").is_match(line)
        || re!(r"\bhow (?:to|do|does|can|should)\b|\berror\b").is_match(&lower);
    // 「Python 怎么样」 and 「怎么学 Python」 want an opinion.
    let opinion = re!("怎么样|怎么学|如何学|怎么看|怎么读(?!取|写|文件)|学好|好学|入门").is_match(line)
        || re!(r"\blearn\b|\bhow (?:old|hard|good|popular)\b").is_match(&lower);
    (how && !opinion && language(line).is_some() && english(line).split(' ').count() > 1).then(|| Code::How(line.to_string()))
}

/// What was found, with the addresses that can be opened.
pub struct Found {
    pub text: String,
    pub links: Vec<String>,
}

/// None when there is nothing on it.
pub fn find(net: &dyn Net, code: &Code, zh: bool) -> Result<Option<Found>, Fail> {
    let read = |url: &str| serde_json::from_str::<Value>(&net.get(url, &[])?).map_err(|_| Fail);
    let list = |rows: Vec<(String, String)>| {
        let links: Vec<String> = rows.iter().map(|r| r.1.clone()).collect();
        let lines: Vec<String> = rows.iter().enumerate().map(|(i, (what, url))| format!("[{}] {what} {url}", i + 1)).collect();
        (!links.is_empty()).then(|| Found { text: lines.join("\n"), links })
    };
    let rows = |all: &Value, row: &dyn Fn(&Value) -> Option<(String, String)>| -> Vec<(String, String)> {
        all.as_array().into_iter().flatten().filter_map(row).take(3).collect()
    };
    match code {
        Code::How(question) => how(&read, question, zh),
        Code::Crates(about) => {
            let about = without(&english(about), Some("rust"));
            let all = read(&url("https://crates.io/api/v1/crates", &[("q", &about), ("per_page", "20")]))?;
            // Of those with the words, the ones that most programs are made with.
            let mut all = all["crates"].as_array().cloned().unwrap_or_default();
            all.sort_by_key(|c| std::cmp::Reverse(c["downloads"].as_u64()));
            Ok(list(rows(&Value::Array(all), &|c| {
                let name = clean(c["name"].as_str()?);
                let version = clean(c["max_stable_version"].as_str().or(c["max_version"].as_str()).unwrap_or_default());
                let text = start(&clean(c["description"].as_str().unwrap_or_default()), 120);
                Some((format!("{name} {version} - {text}"), format!("https://crates.io/crates/{name}")))
            })))
        }
        Code::Npm(about) => {
            let about = without(&english(about), Some("javascript"));
            let all = read(&url("https://registry.npmjs.org/-/v1/search", &[("text", &about), ("size", "3")]))?;
            Ok(list(rows(&all["objects"], &|o| {
                let p = &o["package"];
                let (name, version) = (clean(p["name"].as_str()?), clean(p["version"].as_str().unwrap_or_default()));
                let text = start(&clean(p["description"].as_str().unwrap_or_default()), 120);
                Some((format!("{name} {version} - {text}"), format!("https://www.npmjs.com/package/{name}")))
            })))
        }
        Code::Programs(about) => {
            let language = language(about);
            let mut query = without(&english(about), language);
            if let Some(language) = language {
                query += &format!(" language:{language}");
            }
            let all = read(&url("https://api.github.com/search/repositories", &[("q", query.trim()), ("per_page", "3")]))?;
            Ok(list(rows(&all["items"], &|r| {
                let text = start(&clean(r["description"].as_str().unwrap_or_default()), 120);
                let name = clean(r["full_name"].as_str()?);
                Some((format!("{name} (★{}) - {text}", r["stargazers_count"]), format!("https://github.com/{name}")))
            })))
        }
        Code::Files(words) => files(net, words, zh).map(|rows| match rows {
            Ok(rows) => list(rows),
            Err(text) => Some(Found { text, links: vec![] }),
        }),
    }
}

/// A question without the name of its language, for a place that has only that one.
fn without(text: &str, language: Option<&str>) -> String {
    let Some(language) = language else { return text.to_string() };
    let (name, _) = LANGUAGES.iter().find(|(_, site)| *site == language).expect("a language of the list");
    name.remove(text).split_whitespace().filter(|w| !w.eq_ignore_ascii_case(language)).collect::<Vec<_>>().join(" ")
}

fn how(read: &dyn Fn(&str) -> Result<Value, Fail>, question: &str, zh: bool) -> Result<Option<Found>, Fail> {
    let language = language(question);
    let question = english(question);
    let about = without(&question, language);
    let mut parameters = vec![
        ("q", about.as_str()),
        ("order", "desc"),
        ("sort", "relevance"),
        ("site", "stackoverflow"),
        ("pagesize", "5"),
        ("answers", "1"),
    ];
    if let Some(language) = language {
        parameters.push(("tagged", language));
    }
    let all = read(&url("https://api.stackexchange.com/2.3/search/advanced", &parameters))?;
    // 「Reversing」 is 「reverse」 as well.
    let wanted = words(&about).iter().map(|w| w.trim_end_matches('e').to_string()).collect();
    let questions = all["items"].as_array().map_or(&[][..], |q| q);
    // Of the questions with the same words, the one that most people found useful.
    let like = |q: &Value| {
        let votes = q["score"].as_f64().unwrap_or(0.0).max(1.0).log10() as f32;
        share(&wanted, q["title"].as_str().unwrap_or_default()) + votes * 0.25
    };
    let Some(best) = questions.iter().max_by(|a, b| like(a).total_cmp(&like(b))) else { return Ok(None) };
    let title = clean(best["title"].as_str().unwrap_or_default());
    let Some(id) = best["question_id"].as_u64().filter(|_| share(&wanted, &title) >= 0.5) else { return Ok(None) };
    let answers = url(
        &format!("https://api.stackexchange.com/2.3/questions/{id}/answers"),
        &[("order", "desc"), ("sort", "votes"), ("site", "stackoverflow"), ("pagesize", "1"), ("filter", "withbody")],
    );
    let answers = read(&answers)?;
    let answer = &answers["items"][0];
    let Some(body) = answer["body"].as_str() else { return Ok(None) };
    let link = format!("https://stackoverflow.com/a/{}", answer["answer_id"]);
    let licence = clean(answer["content_license"].as_str().unwrap_or("CC BY-SA"));
    let source = if zh { "来自 Stack Overflow" } else { "From Stack Overflow" };
    let text = format!("{title}\n{}\n{source} ({licence}): {link}", said(body));
    Ok(Some(Found { text, links: vec![link] }))
}

/// The start of an answer: what it says first, and its first code.
fn said(body: &str) -> String {
    let (before, rest) = body.split_once("<pre").unwrap_or((body, ""));
    let text = start(&untagged(&before.replace("</p>", "</p>\n")), 300);
    let code = rest.split_once('>').map_or("", |r| r.1).split("</pre>").next().unwrap_or_default();
    let mut lines: Vec<String> = Vec::new();
    for line in code.replace("<code>", "").replace("</code>", "").trim_matches('\n').lines() {
        let indent = line.chars().take_while(|c| *c == ' ' || *c == '\t').map(|c| if c == '\t' { 4 } else { 1 }).sum::<usize>();
        lines.push(format!("    {}{}", " ".repeat(indent.min(40)), untagged(line)).trim_end().to_string());
        if lines.len() == 15 {
            lines.push("    …".into());
            break;
        }
    }
    [text, lines.join("\n")].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n")
}

/// Files on GitHub, which shows them only to people it knows. Without a token, it says where to look.
type Files = Result<Vec<(String, String)>, String>;

fn files(net: &dyn Net, words: &str, zh: bool) -> Result<Files, Fail> {
    let page = format!("https://github.com/search?type=code&q={}", encode(words));
    let Some(token) = net.github() else {
        return Ok(Err(if zh {
            format!(
                "GitHub 只让登录的人搜代码。把你的令牌放进环境变量 RUSTBOT_GITHUB_TOKEN，我就能搜；也可以登录后自己看：{page}"
            )
        } else {
            format!("GitHub lets only people who are signed in search code. Put a token of yours in RUSTBOT_GITHUB_TOKEN and I can, or look yourself: {page}")
        }));
    };
    let address = url("https://api.github.com/search/code", &[("q", words), ("per_page", "3")]);
    let headers = [("authorization", format!("Bearer {token}")), ("accept", "application/vnd.github.text-match+json".into())];
    let headers: Vec<(&str, &str)> = headers.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let all: Value = serde_json::from_str(&net.get(&address, &headers)?).map_err(|_| Fail)?;
    let row = |f: &Value| {
        let name = format!("{}/{}", f["repository"]["full_name"].as_str()?, f["path"].as_str()?);
        let text = start(&clean(f["text_matches"][0]["fragment"].as_str().unwrap_or_default()), 160);
        Some((format!("{} - {text}", clean(&name)), clean(f["html_url"].as_str()?)))
    };
    Ok(Ok(all["items"].as_array().into_iter().flatten().filter_map(row).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_is_asked_for_in_these_ways() {
        let how = |q: &str| Some(Code::How(q.into()));
        assert_eq!(ask("Rust怎么反转字符串？"), how("Rust怎么反转字符串"));
        assert_eq!(ask("how do I reverse a string in python?"), how("how do I reverse a string in python"));
        assert!(matches!(ask("帮我找个 Rust 解析 JSON 的库"), Some(Code::Crates(_))));
        assert!(matches!(ask("搜一下 npm 日期 包"), Some(Code::Npm(_))));
        assert!(matches!(ask("在 GitHub 上搜聊天机器人"), Some(Code::Programs(_))));
        assert!(matches!(ask("find a terminal chatbot on GitHub"), Some(Code::Programs(_))));
        assert_eq!(ask("搜代码 spawn_blocking"), Some(Code::Files("spawn_blocking".into())));
        assert_eq!(ask("search code for spawn_blocking"), Some(Code::Files("spawn_blocking".into())));
    }

    #[test]
    fn what_only_names_a_language_is_not_about_code() {
        for line in [
            "Python怎么样",
            "怎么学 Python",
            "how do I go to the station",
            "怎么做红烧肉",
            "你是用 Rust 写的吗",
            "how hard is Rust to learn",
            "找个对象",
        ] {
            assert_eq!(ask(line), None, "{line}");
        }
    }

    #[test]
    fn a_question_is_put_in_english() {
        assert_eq!(english("Rust怎么反转字符串"), "Rust reverse string");
        assert_eq!(without("Rust reverse string", Some("rust")), "reverse string");
        assert_eq!(language("go语言怎么读取文件"), Some("go"));
        assert_eq!(language("I go home"), None);
    }

    #[test]
    fn an_answer_keeps_the_lines_of_its_code() {
        let body =
            "<p>Do <code>this</code>:</p>\n<pre class=\"x\"><code>fn main() {\n    a(&lt;1&gt;);\n}\n</code></pre><p>More.</p>";
        assert_eq!(said(body), "Do this:\n    fn main() {\n        a(<1>);\n    }");
    }
}
