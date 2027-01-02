//! Answers from Wikipedia, in the words of its articles.

use serde_json::Value;

use crate::html::clean;
use crate::likeness::{sentences, share, start, topic, words};
use crate::net::{url, Fail, Net};

pub struct Found {
    pub title: String,
    pub text: String,
    pub url: String,
    /// How well it answers, from 0 to 1.
    pub like: f32,
}

/// Without what sets articles of one name apart: 「Rust (programming language)」.
fn plain(title: &str) -> &str {
    title.split(['(', '（']).next().unwrap_or(title).trim()
}

pub fn search(net: &dyn Net, lang: &str, question: &str) -> Result<Option<Found>, Fail> {
    let about = topic(question);
    if about.is_empty() {
        return Ok(None);
    }
    let base = format!("https://{lang}.wikipedia.org/w/api.php");
    let mut parameters = vec![
        ("action", "query"),
        ("format", "json"),
        ("formatversion", "2"),
        ("generator", "search"),
        ("gsrlimit", "5"),
        ("gsrsearch", about.as_str()),
        ("prop", "extracts|info"),
        ("inprop", "url"),
        ("exintro", "1"),
        ("explaintext", "1"),
        ("exlimit", "5"),
    ];
    if lang == "zh" {
        parameters.push(("variant", "zh-cn"));
    }
    let answer: Value = serde_json::from_str(&net.get(&url(&base, &parameters), &[])?).map_err(|_| Fail)?;
    let pages = answer["query"]["pages"].as_array().map_or(&[][..], |p| p);
    let wanted = words(question);
    let mut best: Option<Found> = None;
    for page in pages {
        let text = |key: &str| page[key].as_str().unwrap_or_default();
        let title = clean(text("title"));
        let extract = text("extract");
        if extract.trim().is_empty() {
            continue;
        }
        let own = words(plain(&title));
        // An article on the very thing says what it is; one that only has the words may be on anything.
        let named = !own.is_empty() && own.iter().all(|w| wanted.contains(w));
        let about_it = own.iter().filter(|w| wanted.contains(*w)).count() as f32 / wanted.len().max(1) as f32;
        let order = page["index"].as_u64().unwrap_or(9) as f32;
        let like =
            share(&wanted, &format!("{title} {extract}")) * 0.6 + about_it * 0.3 + if named { 0.15 } else { 0.0 } - order * 0.01;
        if best.as_ref().is_some_and(|b| b.like >= like) {
            continue;
        }
        // What the question asks beyond the title is looked for in the article.
        let rest: std::collections::HashSet<String> = wanted.iter().filter(|w| !own.contains(*w)).cloned().collect();
        let all = sentences(extract);
        let (mut at, mut most) = (0, 0.0);
        for (i, sentence) in all.iter().enumerate() {
            let has = share(&rest, sentence);
            if has > most {
                (at, most) = (i, has);
            }
        }
        let text = clean(&start(&all[at..].join("\n"), 220));
        best = Some(Found { title, text, url: text_url(page), like });
    }
    Ok(best)
}

fn text_url(page: &Value) -> String {
    // With the characters as they are, an address is shorter and can be read.
    let address = page["canonicalurl"].as_str().or(page["fullurl"].as_str()).unwrap_or_default();
    clean(&crate::net::decode(address)).replace(' ', "_")
}
