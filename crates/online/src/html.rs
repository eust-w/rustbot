//! The text of a page. Only what people read is kept, as plain text: nothing in it is ever followed.

/// A page as its title and its paragraphs.
#[derive(Debug, Default, PartialEq)]
pub struct Page {
    pub title: String,
    pub parts: Vec<String>,
}

/// Elements with nothing to read in them.
const SKIPPED: [&str; 14] = [
    "script", "style", "noscript", "svg", "nav", "header", "footer", "aside", "form", "template", "iframe", "button", "select",
    "textarea",
];
/// Elements that do not end a paragraph.
const INLINE: [&str; 20] = [
    "a", "b", "i", "em", "strong", "span", "code", "sub", "sup", "small", "mark", "u", "s", "q", "cite", "abbr", "font", "time",
    "kbd", "wbr",
];

/// The character an entity stands for.
fn entity(name: &str) -> Option<char> {
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" | "ensp" | "emsp" | "thinsp" => ' ',
        "ndash" => '–',
        "mdash" => '—',
        "hellip" => '…',
        "middot" => '·',
        "copy" => '©',
        "reg" => '®',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "laquo" => '«',
        "raquo" => '»',
        "deg" => '°',
        "times" => '×',
        "eacute" => 'é',
        _ => {
            let number = name.strip_prefix('#')?;
            let code = match number.strip_prefix(['x', 'X']) {
                Some(hex) => u32::from_str_radix(hex, 16).ok()?,
                None => number.parse().ok()?,
            };
            char::from_u32(code)?
        }
    })
}

/// Text with its entities read, its spaces single, and nothing in it that a terminal would act on.
pub fn clean(text: &str) -> String {
    let (mut out, mut rest) = (String::new(), text);
    while let Some(at) = rest.find('&') {
        out += &rest[..at];
        rest = &rest[at..];
        let end = rest.char_indices().take(12).find(|c| c.1 == ';').map(|c| c.0);
        match end.and_then(|end| Some((entity(&rest[1..end])?, end))) {
            Some((c, end)) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out += rest;
    // Marks that turn the direction of the writing can make a text read as another.
    let hidden = |c: char| matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{2069}' | '\u{feff}');
    let seen: String = out.chars().filter(|c| !hidden(*c)).map(|c| if c.is_control() { ' ' } else { c }).collect();
    seen.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Text without the tags in it.
pub fn untagged(html: &str) -> String {
    let (mut out, mut inside) = (String::new(), false);
    for c in html.chars() {
        match c {
            '<' => inside = true,
            '>' if inside => inside = false,
            _ if !inside => out.push(c),
            _ => {}
        }
    }
    clean(&out)
}

/// Where the next closing tag of an element starts, in any case of letters.
fn closing(html: &str, name: &str) -> Option<usize> {
    let bytes = html.as_bytes();
    let tag = format!("</{name}");
    (0..bytes.len().saturating_sub(tag.len() - 1)).find(|i| bytes[*i..*i + tag.len()].eq_ignore_ascii_case(tag.as_bytes()))
}

pub fn read(html: &str) -> Page {
    let (mut page, mut part, mut rest) = (Page::default(), String::new(), html);
    let mut end = |part: &mut String| {
        let text = clean(part);
        part.clear();
        if !text.is_empty() {
            page.parts.push(text);
        }
    };
    let mut title = None;
    // Names that are never closed, not to be searched for again.
    let mut open: Vec<String> = Vec::new();
    while let Some(at) = rest.find('<') {
        part += &rest[..at];
        rest = &rest[at..];
        if let Some(comment) = rest.strip_prefix("<!--") {
            rest = comment.find("-->").map_or("", |i| &comment[i + 3..]);
            continue;
        }
        let Some(close) = rest.find('>') else {
            rest = "";
            break;
        };
        let (tag, after) = (&rest[1..close], &rest[close + 1..]);
        let name: String = tag.chars().take_while(|c| c.is_ascii_alphanumeric()).collect::<String>().to_ascii_lowercase();
        rest = after;
        if name == "title" && title.is_none() {
            let until = closing(after, "title").unwrap_or(after.len());
            title = Some(clean(&after[..until]));
            rest = &after[until..];
        } else if SKIPPED.contains(&name.as_str()) && !tag.ends_with('/') && !open.contains(&name) {
            // What is never closed is skipped as a tag only, not with the rest of the page.
            match closing(after, &name) {
                Some(i) => rest = &after[i..],
                None => open.push(name),
            }
        } else if !INLINE.contains(&name.as_str()) && !INLINE.contains(&tag.trim_start_matches('/')) {
            end(&mut part);
        }
    }
    part += rest;
    end(&mut part);
    // Menus and buttons are short; what is written to be read is not.
    let long = |p: &String| p.chars().map(|c| if c as u32 > 0x2e80 { 2 } else { 1 }).sum::<usize>() >= 50;
    if page.parts.iter().any(long) {
        page.parts.retain(long);
    }
    page.title = title.unwrap_or_default();
    page
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_is_its_title_and_what_is_written_on_it() {
        let page = read(
            "<html><head><title>A &amp; B</title><style>p{}</style><script>if (a<b) alert('no')</script></head><body>\
             <nav><a href=/>Home</a></nav><!-- <p>no</p> --><p>The first paragraph has <b>enough</b> words in it to be one &#8212; so \
             it is kept.</p><p>short</p><div>The second paragraph is also long enough to be read by someone.</div></body>",
        );
        assert_eq!(page.title, "A & B");
        assert_eq!(page.parts.len(), 2, "{page:?}");
        assert_eq!(page.parts[0], "The first paragraph has enough words in it to be one — so it is kept.");
    }

    #[test]
    fn nothing_reaches_the_terminal_that_it_would_act_on() {
        assert_eq!(clean("a\x1b[2Jb&#27;[31mc\u{202e}d"), "a [2Jb [31mcd");
    }

    #[test]
    fn broken_pages_are_read_as_far_as_they_go() {
        for html in
            ["", "<", "<p", "&", "&;", "&#xffffffff;", "<script>", "<!--", "<title>", "</", "é<é>é", "<SCRIPT>a</Script>b"]
        {
            read(html);
            untagged(html);
        }
        assert_eq!(read("<SCRIPT>a</Script>b").parts, ["b"]);
    }
}
