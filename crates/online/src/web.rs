//! Pages on the whole web, from the plain version of DuckDuckGo. It has no promised form: what cannot be
//! read is as good as nothing found.

use rules::re;

use crate::html::{clean, untagged};
use crate::net::{decode, url, Fail, Net};

#[derive(Debug, Clone, PartialEq)]
pub struct Hit {
    pub title: String,
    pub text: String,
    pub url: String,
}

pub fn search(net: &dyn Net, question: &str) -> Result<Vec<Hit>, Fail> {
    let page = net.get(&url("https://html.duckduckgo.com/html/", &[("q", question)]), &[])?;
    Ok(hits(&page))
}

fn hits(page: &str) -> Vec<Hit> {
    let mut out: Vec<Hit> = Vec::new();
    for part in page.split("class=\"result__a\"").skip(1) {
        let Some(link) = re!(r#"^[^>]*href="([^"]+)"[^>]*>([\s\S]*?)</a>"#).at_start(part) else { continue };
        let address = clean(link.str(1));
        let address = re!(r"[?&]uddg=([^&]+)").search(&address).map_or(address.clone(), |m| decode(m.str(1)));
        // Advertisements lead back to the search engine.
        if !address.starts_with("http") || address.contains("duckduckgo.com/") {
            continue;
        }
        let text =
            re!(r#"class="result__snippet"[^>]*>([\s\S]*?)</a>"#).search(part).map_or(String::new(), |m| untagged(m.str(1)));
        let hit = Hit { title: untagged(link.str(2)), text, url: clean(&address) };
        if !hit.title.is_empty() && !out.iter().any(|h| h.url == hit.url) {
            out.push(hit);
        }
        if out.len() == 5 {
            break;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_found_is_read_and_advertisements_are_not() {
        let page = r##"<a class="result__a" href="//duckduckgo.com/y.js?ad=1">Buy</a>
            <a rel="nofollow" class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Fa.org%2Fx%3Fb%3Dc&amp;rut=1">A &amp; <b>B</b></a>
            <a class="result__snippet" href="#">Some <b>words</b>.</a>"##;
        assert_eq!(hits(page), [Hit { title: "A & B".into(), text: "Some words.".into(), url: "https://a.org/x?b=c".into() }]);
        assert!(hits("").is_empty() && hits("class=\"result__a\"").is_empty());
    }
}
