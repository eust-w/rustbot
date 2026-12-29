//! One form for everything that can be written in several ways, so that `Cómo estás`, `como estas` and
//! `COMO ESTAS` are the same line. The patterns in `data/` are folded in the same way, and so can be
//! written as the language is.

use rules::text::one_width;
use unicode_normalization::char::{decompose_canonical, is_combining_mark};

#[derive(Debug, Clone, Copy, PartialEq)]
#[allow(dead_code, reason = "a build may have only some of the languages")]
pub enum Script {
    Hangul,
    Latin,
    /// Latin, in which ä may be typed as ae.
    German,
    Cyrillic,
    Arabic,
}

/// One character as it is compared.
fn fold_char(script: Script, c: char, out: &mut String) {
    let plain = |c: char, out: &mut String| {
        decompose_canonical(c, |d| {
            if !is_combining_mark(d) {
                out.push(d)
            }
        })
    };
    for c in c.to_lowercase() {
        match (script, c) {
            (_, '\'' | '’' | '‘' | '`' | '´' | 'ʼ') => out.push(' '),
            (Script::German, 'ä') => out.push_str("ae"),
            (Script::German, 'ö') => out.push_str("oe"),
            (Script::German, 'ü') => out.push_str("ue"),
            (Script::German, 'ß') => out.push_str("ss"),
            (Script::Latin, 'œ') => out.push_str("oe"),
            (Script::Latin | Script::German, _) => plain(c, out),
            (Script::Cyrillic, 'ё') => out.push('е'),
            (Script::Arabic, '\u{64b}'..='\u{65f}' | '\u{670}' | 'ـ') => {}
            (Script::Arabic, 'أ' | 'إ' | 'آ' | 'ٱ') => out.push('ا'),
            (Script::Arabic, 'ى') => out.push('ي'),
            (Script::Arabic, 'ة') => out.push('ه'),
            (Script::Arabic, '؟') => out.push('?'),
            (Script::Arabic, '،') => out.push(','),
            (Script::Arabic, '؛') => out.push(';'),
            (Script::Arabic, '٫') => out.push('.'),
            (Script::Arabic, '٬') => out.push(','),
            (Script::Arabic, '٠'..='٩') => out.push((b'0' + (c as u32 - '٠' as u32) as u8) as char),
            _ => out.push(c),
        }
    }
}

pub fn fold(script: Script, text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    text.chars().for_each(|c| fold_char(script, c, &mut out));
    out
}

fn one_space(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// A line as the modules read it, with its punctuation.
pub fn normalize(script: Script, text: &str) -> String {
    // Raised figures would otherwise become part of the number: 5² is not 52.
    let text = re!(r"(?<=[\d)])\s*([²³])").replace(text, |m| if m.str(1) == "²" { "^2".into() } else { "^3".into() });
    let text = one_width(&text).replace('\u{2044}', "/").replace('。', ". ");
    // The hyphen of est-il is a space, that of 5-3 is not.
    one_space(&re!(r"(?<=[^\W\d])-(?=[^\W\d])").replace(&fold(script, &text), |_| " ".into()))
}

/// The words alone.
pub fn bare(text: &str) -> String {
    let words: String = text.chars().map(|c| if c.is_alphanumeric() { c } else { ' ' }).collect();
    one_space(&words)
}

/// A part of the normalized line as the user wrote it, with its capitals and accents.
pub fn original(script: Script, raw: &str, part: &str) -> String {
    let raw: Vec<char> = one_space(&one_width(raw)).chars().collect();
    let (mut folded, mut from) = (Vec::new(), Vec::new());
    for (i, c) in raw.iter().enumerate() {
        let mut out = String::new();
        fold_char(script, *c, &mut out);
        for f in out.chars() {
            folded.push(if f == '-' { ' ' } else { f });
            from.push(i);
        }
    }
    let part: Vec<char> = part.chars().map(|c| if c == '-' { ' ' } else { c }).collect();
    let at = folded.windows(part.len().max(1)).position(|w| w == part);
    match at {
        Some(at) => raw[from[at]..=from[at + part.len() - 1]].iter().collect(),
        None => part.iter().collect(),
    }
}

/// A name as it is written: with capitals, where there are any, if the user typed none.
pub fn name(text: &str) -> String {
    if text.chars().any(char::is_uppercase) {
        return text.into();
    }
    let mut start = true;
    let upper = |c: char| {
        let first = std::mem::replace(&mut start, matches!(c, ' ' | '-' | '\''));
        if first {
            c.to_uppercase().collect()
        } else {
            String::from(c)
        }
    };
    text.chars().map(upper).collect()
}

/// A sentence that starts with a word from a table.
pub fn sentence(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |c| c.to_uppercase().chain(chars).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spellings_are_evened_out() {
        for (script, text, want) in [
            (Script::Latin, "¿Cómo  ESTÁS, señor?", "¿como estas, senor?"),
            (Script::Latin, "J’ai mal au cœur", "j ai mal au coeur"),
            (Script::German, "Größe für Ärzte", "groesse fuer aerzte"),
            (Script::Cyrillic, "Ещё йод", "еще йод"),
            (Script::Arabic, "كَيْفَ الأحْوالُ؟ ٣٫٥", "كيف الاحوال? 3.5"),
            (Script::Hangul, "안녕하세요 ５", "안녕하세요 5"),
            (Script::Latin, "5² + 1", "5^2 + 1"),
            (Script::Latin, "91 est-il -3-2", "91 est il -3-2"),
        ] {
            assert_eq!(normalize(script, text), want);
        }
    }

    #[test]
    fn what_the_user_wrote_is_found_again() {
        assert_eq!(original(Script::Latin, "Hola, me llamo  José Ñu.", "jose nu"), "José Ñu");
        assert_eq!(original(Script::German, "Ich heiße Jörg", "joerg"), "Jörg");
        assert_eq!(original(Script::Latin, "Je m’appelle Jean-Loup !", "jean loup"), "Jean-Loup");
        assert_eq!(original(Script::Arabic, "اسمي أحمد", "احمد"), "أحمد");
        assert_eq!(name("jean-pierre"), "Jean-Pierre");
    }
}
