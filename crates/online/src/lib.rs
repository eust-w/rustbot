//! What RustBot looks up on the network, when the user has allowed it.
//!
//! There is still no model: an answer is a sentence of the page it was found on, with the address. The rules
//! answer first. What they know is kept, and a cry for help is never sent anywhere.

mod act;
mod ask;
mod code;
pub mod driver;
mod html;
mod likeness;
pub mod net;
mod weather;
mod web;
mod wiki;

use act::Acting;
use ask::Ask;
use code::Code;
use driver::Driver;
use likeness::{share, start, words};
use net::{Http, Net};
use web::Hit;

/// What the rules made of a line.
pub struct Offline<'a> {
    /// The code of the language that the line is in.
    pub lang: &'a str,
    /// They had no answer.
    pub unsure: bool,
    /// What they say.
    pub reply: &'a str,
    /// They took it for a cry for help.
    pub safety: bool,
    /// What the user is called, which is not to be sent.
    pub name: Option<&'a str>,
}

pub struct Reply {
    pub text: String,
    pub module: &'static str,
}

/// A page being read, and how far.
struct Reading {
    parts: Vec<String>,
    next: usize,
}

pub struct Online {
    net: Box<dyn Net>,
    /// The addresses given last, for 「打开第二条」.
    links: Vec<String>,
    reading: Option<Reading>,
    /// Set when it may also work pages and programs.
    acting: Option<Acting>,
}

impl Default for Online {
    fn default() -> Online {
        Online::with(Box::new(Http::default()))
    }
}

/// How many characters are said of a page at once.
const PAGE: usize = 400;
/// How well an article or a page has to answer to be given for an answer.
const LIKE: f32 = 0.62;

/// What is asked for in so many words is sent. A question is, unless there is something private in it, which
/// the 「I」 of 「how do I」 is not.
fn sendable(code: &Code, name: Option<&str>) -> bool {
    match code {
        Code::How(question) => {
            let question = rules::re!(r"(?i)\bhow (?:do|can|should|could) i\b").replace(question, |_| "how to".into());
            ask::may_be_sent(&format!("{question}？"), name)
        }
        _ => true,
    }
}

/// Whether a reply to a question on a programming language says nothing of it, and so took it for something else.
fn beside(line: &str, reply: &str) -> bool {
    let to_it = rules::re!(r"(?i)你|您|\b(?:you|your)\b").is_match(line);
    !to_it && code::language(line).is_some_and(|language| !reply.to_lowercase().contains(language))
}

/// What a page says, and where.
fn quote(text: &str, title: &str, url: &str) -> String {
    if text.chars().any(|c| c as u32 > 0x2e80) {
        format!("{text}（{title}）{url}")
    } else {
        format!("{text} ({title}) {url}")
    }
}

impl Online {
    pub fn with(net: Box<dyn Net>) -> Online {
        Online { net, links: vec![], reading: None, acting: None }
    }

    /// Lets it work a browser of its own and the programs of this computer, as the user tells it.
    pub fn acting(self, driver: Box<dyn Driver>) -> Online {
        Online { acting: Some(Acting::with(driver)), ..self }
    }

    /// What to say in place of the rules' reply, or None to keep it.
    pub fn answer(&mut self, line: &str, offline: &Offline) -> Option<Reply> {
        if offline.safety {
            return None;
        }
        // The other languages get what is found, and these few words in English.
        let zh = offline.lang == "zh";
        if let Some(text) = self.acting.as_mut().and_then(|a| a.answer(line, zh)) {
            return Some(Reply { text, module: "act" });
        }
        let say = |zh_text: &str, en_text: &str| if zh { zh_text.to_string() } else { en_text.to_string() };
        let (text, module) = match ask::ask(line) {
            Some(Ask::Status) => {
                let text = say(
                    "能，你开了联网。规则答不上来的问题、天气和你让我搜的，我会去查，并附上链接；你说的私事不会发出去。",
                    "Yes, you have turned that on. I look up the weather, what you ask me to search for, and questions my rules can't answer, and I give the link. What you tell me about yourself isn't sent.",
                );
                (text, "online")
            }
            Some(Ask::Weather { place, .. }) if place.is_empty() => {
                (say("哪个城市的？比如说「上海天气」。", "For which city? Say \"weather in Paris\", for example."), "weather")
            }
            Some(Ask::Weather { place, day }) => {
                let text = match weather::weather(&*self.net, &place, day, zh) {
                    Ok(Some(text)) => text,
                    Ok(None) => say("没找到这个地方，换个城市名试试。", "I couldn't find that place. Try the name of a city."),
                    Err(_) => say(
                        "天气没查到，可能是网络不通，过会儿再试。",
                        "I couldn't get the weather just now. Try again in a while.",
                    ),
                };
                (text, "weather")
            }
            Some(Ask::Read(url)) => (self.read(&url, zh), "page"),
            Some(Ask::Open(n)) => match self.links.get(n - 1).cloned() {
                Some(url) => (self.read(&url, zh), "page"),
                None if self.links.is_empty() => return None,
                None => (say("没有这一条。", "There is no such result."), "page"),
            },
            Some(Ask::More) => {
                self.reading.as_ref()?;
                (self.more(zh), "page")
            }
            Some(Ask::Search(query)) => {
                let text = self.search(offline.lang, &query, true).unwrap_or_else(|| {
                    say("没查到，也可能是网络不通。换几个词再试试。", "I found nothing, or the network is down. Try other words.")
                });
                (text, "web")
            }
            Some(Ask::Code(code)) if sendable(&code, offline.name) => match code::find(&*self.net, &code, zh) {
                Ok(Some(found)) => {
                    self.links = found.links;
                    (found.text, "code")
                }
                // How something is done may also be written elsewhere.
                _ => match &code {
                    Code::How(question) => (self.search(offline.lang, question, true)?, "web"),
                    _ => (
                        say(
                            "没查到，也可能是对方限制了次数。换几个词，或者过会儿再试。",
                            "I found nothing, or the site has had enough of me for now. Try other words, or later.",
                        ),
                        "code",
                    ),
                },
            },
            Some(Ask::Live(query)) if ask::may_be_sent(&format!("{query}？"), offline.name) => (self.live(&query)?, "web"),
            _ if (offline.unsure || beside(line, offline.reply)) && ask::may_be_sent(line, offline.name) => {
                (self.search(offline.lang, line, false)?, "web")
            }
            _ => return None,
        };
        Some(Reply { text, module })
    }

    /// The best answer found. When nothing answers it, someone who asked for a search gets the pages.
    fn search(&mut self, lang: &str, query: &str, told: bool) -> Option<String> {
        let found = wiki::search(&*self.net, lang, query).ok().flatten();
        if let Some(f) = found.filter(|f| f.like >= LIKE) {
            self.links = vec![f.url.clone()];
            return Some(quote(&f.text, &f.title, &f.url));
        }
        let hits = web::search(&*self.net, query).ok()?;
        let wanted = words(query);
        let like = |h: &Hit| share(&wanted, &format!("{} {}", h.title, h.text));
        // Of two that are as good, the one that the search engine has first.
        let best = hits.iter().rev().filter(|h| !h.text.is_empty()).max_by(|a, b| like(a).total_cmp(&like(b)))?;
        if !told && like(best) < LIKE {
            return None;
        }
        let best = best.clone();
        self.links = vec![best.url.clone()];
        let mut text = quote(&start(&best.text, 200), &best.title, &best.url);
        if told {
            for (i, h) in hits.iter().filter(|h| h.url != best.url).take(2).enumerate() {
                text += &format!("\n[{}] {} {}", i + 2, h.title, h.url);
                self.links.push(h.url.clone());
            }
        }
        Some(text)
    }

    /// Pages about what changes from day to day. None of them is taken for the answer.
    fn live(&mut self, query: &str) -> Option<String> {
        let hits = web::search(&*self.net, query).ok().filter(|h| !h.is_empty())?;
        self.links = hits.iter().take(3).map(|h| h.url.clone()).collect();
        let list =
            hits.iter().take(3).enumerate().map(|(i, h)| format!("[{}] {} - {} {}", i + 1, h.title, start(&h.text, 90), h.url));
        Some(list.collect::<Vec<_>>().join("\n"))
    }

    fn read(&mut self, url: &str, zh: bool) -> String {
        let page = match self.net.get(url, &[]) {
            Ok(page) => html::read(&page),
            Err(_) if zh => return "这个网页没打开，可能是地址不对、网络不通，或者它不是文字网页。".into(),
            Err(_) => return "I couldn't open that page: the address may be wrong, the network down, or it isn't text.".into(),
        };
        self.links = vec![url.into()];
        if page.parts.is_empty() {
            self.reading = None;
            return if zh {
                format!("《{}》里没有读得出的文字，它可能要靠脚本才显示。", page.title)
            } else {
                format!("\"{}\" has no text that I can read; it may need scripts to show any.", page.title)
            };
        }
        self.reading = Some(Reading { parts: page.parts, next: 0 });
        let text = self.more(zh);
        match (page.title.is_empty(), zh) {
            (true, _) => text,
            (_, true) => format!("《{}》：{text}", page.title),
            _ => format!("{}: {text}", page.title),
        }
    }

    /// The next of the page being read.
    fn more(&mut self, zh: bool) -> String {
        let Some(reading) = &mut self.reading else { return String::new() };
        let (mut out, mut long) = (Vec::new(), 0);
        while let Some(part) = reading.parts.get(reading.next).filter(|p| long == 0 || long + p.chars().count() <= PAGE) {
            long += part.chars().count();
            out.push(start(part, PAGE));
            reading.next += 1;
        }
        let left = reading.next < reading.parts.len();
        if !left {
            self.reading = None;
        }
        let end = match (left, zh) {
            (true, true) => "（说「继续」接着看）",
            (true, false) => "(Say \"more\" for the rest.)",
            _ => "",
        };
        format!("{} {end}", out.join(" ")).trim().to_string()
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::rc::Rc;

    use super::*;
    use crate::net::Fail;

    /// The network as it was: what each address that has some words in it gives. Keeps what was asked for.
    struct Kept(Vec<(&'static str, &'static str)>, Rc<RefCell<Vec<String>>>);

    impl Net for Kept {
        fn get(&self, url: &str, _: &[(&str, &str)]) -> Result<String, Fail> {
            self.1.borrow_mut().push(url.into());
            self.0.iter().find(|(part, _)| url.contains(part)).map(|(_, page)| page.to_string()).ok_or(Fail)
        }
    }

    const HIGGS: &str = r#"{"query":{"pages":[
        {"index":2,"title":"Peter Higgs","extract":"Peter Higgs was a physicist.","fullurl":"https://en.wikipedia.org/wiki/Peter_Higgs"},
        {"index":1,"title":"Higgs boson","extract":"The Higgs boson is a particle.","fullurl":"https://en.wikipedia.org/wiki/Higgs_boson"}]}}"#;
    const HITS: &str = r#"<a class="result__a" href="https://a.org/1">One</a><a class="result__snippet">Text one.</a>
        <a class="result__a" href="https://a.org/2">Two</a><a class="result__snippet">Text two.</a>"#;

    fn online(pages: &[(&'static str, &'static str)]) -> (Online, Rc<RefCell<Vec<String>>>) {
        let asked = Rc::new(RefCell::new(vec![]));
        (Online::with(Box::new(Kept(pages.to_vec(), asked.clone()))), asked)
    }

    fn offline(lang: &str, unsure: bool) -> Offline<'_> {
        Offline { lang, unsure, safety: false, reply: "", name: None }
    }

    fn text(online: &mut Online, line: &str, offline: &Offline) -> String {
        online.answer(line, offline).map_or(String::new(), |r| r.text)
    }

    #[test]
    fn a_question_that_the_rules_cannot_answer_is_answered_by_the_article_on_it() {
        let (mut o, _) = online(&[("wikipedia", HIGGS)]);
        let said = text(&mut o, "What is the Higgs boson?", &offline("en", true));
        assert_eq!(said, "The Higgs boson is a particle. (Higgs boson) https://en.wikipedia.org/wiki/Higgs_boson");
    }

    #[test]
    fn nothing_is_sent_that_the_rules_answer_or_that_is_private_or_a_cry_for_help() {
        let (mut o, asked) = online(&[("", HIGGS)]);
        assert!(o.answer("What is the Higgs boson?", &offline("en", false)).is_none());
        assert!(o.answer("Why did my wife leave me?", &offline("en", true)).is_none());
        assert!(o.answer("我得了什么病", &offline("zh", true)).is_none());
        let safety = Offline { safety: true, ..offline("zh", true) };
        assert!(o.answer("搜一下怎么自杀", &safety).is_none());
        let named = Offline { name: Some("Ann"), ..offline("en", true) };
        assert!(o.answer("Who is Ann?", &named).is_none());
        assert!(asked.borrow().is_empty());
    }

    #[test]
    fn a_question_on_a_language_taken_for_another_is_looked_up() {
        assert!(beside("What does lifetime mean in Rust?", "A Lifetime ISA pays 25%"));
        assert!(!beside("Rust是什么", "Rust 是一门编程语言"));
        assert!(!beside("你会 Python 吗", "会一点"));
        assert!(!beside("人生的意义是什么", "没有标准答案"));
    }

    #[test]
    fn code_is_found_on_stack_overflow_and_keeps_its_lines() {
        let (mut o, asked) = online(&[
            (
                "/answers",
                r#"{"items":[{"answer_id":7,"content_license":"CC BY-SA 4.0","body":"<p>So:</p><pre><code>a\n  b</code></pre>"}]}"#,
            ),
            ("stackexchange", r#"{"items":[{"question_id":1,"score":9,"title":"Reversing a string in Rust"}]}"#),
        ]);
        let said = text(&mut o, "Rust怎么反转字符串？", &offline("zh", false));
        assert_eq!(
            said,
            "Reversing a string in Rust\nSo:\n    a\n      b\n来自 Stack Overflow (CC BY-SA 4.0): https://stackoverflow.com/a/7"
        );
        assert!(asked.borrow()[0].contains("tagged=rust") && asked.borrow()[0].contains("q=reverse%20string"));
        assert!(o.answer("how do I fix my wife's python error", &offline("en", false)).is_none());
        assert!(text(&mut o, "搜代码 spawn", &offline("zh", false)).contains("RUSTBOT_GITHUB_TOKEN"));
    }

    #[test]
    fn what_was_found_can_be_opened_and_read_on() {
        let long: &'static str =
            Box::leak(format!("<title>T</title><p>{}</p><p>{}</p>", "a".repeat(300), "b".repeat(300)).into());
        let (mut o, asked) = online(&[("duckduckgo", HITS), ("a.org/2", long)]);
        let zh = offline("zh", false);
        let said = text(&mut o, "搜一下别的东西", &zh);
        assert!(said.contains("https://a.org/1") && said.contains("[2] Two https://a.org/2"), "{said}");
        assert!(text(&mut o, "打开第二条", &zh).contains("继续"));
        assert_eq!(asked.borrow().last().unwrap(), "https://a.org/2");
        assert_eq!(text(&mut o, "继续", &zh), "b".repeat(300));
        assert!(o.answer("继续", &zh).is_none());
    }

    #[test]
    fn without_a_connection_only_what_was_asked_for_is_apologised_for() {
        let (mut o, _) = online(&[]);
        assert!(o.answer("What is the Higgs boson?", &offline("en", true)).is_none());
        assert!(text(&mut o, "搜一下黑洞", &offline("zh", false)).contains("没查到"));
        assert!(text(&mut o, "上海天气", &offline("zh", false)).contains("没查到"));
        assert!(text(&mut o, "打开 https://a.org", &offline("zh", false)).contains("没打开"));
        // Replies that cannot be read are as good as none.
        let (mut o, _) = online(&[("", "<html>blocked")]);
        assert!(o.answer("What is the Higgs boson?", &offline("en", true)).is_none());
    }

    #[test]
    fn the_weather_is_said_with_its_place_and_source() {
        let (mut o, _) = online(&[
            ("geocoding", r#"{"results":[{"name":"上海","latitude":31.2,"longitude":121.5,"country":"中国"}]}"#),
            (
                "forecast",
                r#"{"current":{"temperature_2m":4.2},"daily":{"weather_code":[3,61],"temperature_2m_max":[6,8],
                "temperature_2m_min":[-2,1],"precipitation_probability_max":[0,80]}}"#,
            ),
        ]);
        let zh = offline("zh", false);
        let said = text(&mut o, "今天上海天气怎么样", &zh);
        assert_eq!(said, "上海（中国）今天阴，-2 到 6 度，现在 4 度，降水概率 0%。来源：https://open-meteo.com/");
        assert!(text(&mut o, "上海明天会下雨吗", &zh).contains("明天小雨，1 到 8 度，降水概率 80%"));
    }
}
