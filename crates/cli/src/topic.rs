//! What a conversation was about when it changes its language: after "What is the capital of Australia?",
//! "Et du Canada ?" still asks for a capital.
//!
//! Each engine keeps its own last question. When another language takes over, it is given the same kind
//! of question in its own words, for its own "and ...?" rules to ask again.

use rules::re;
use rules::re::Re;
use rules::runtime::Slot;

use crate::language::Lang;

/// The kinds of question that every language has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Topic {
    Capital,
    Date,
}

impl Topic {
    /// What the conversation is about after a line, given what it was about before.
    pub fn after(line: &str, before: Option<Topic>) -> Option<Topic> {
        let capital: &Re = re!(
            r"(?i)\bcapital(?:e)?\s+(?:city\s+)?(?:of|de|du|des|d['’])|\bcapital(?:e)? (?:is|est|es|tiene)\b|\bhauptstadt\b|\bстолиц[а-я]\b|عاصمة|수도(?!꼭지|관|세|권|요금)|首都"
        );
        let date: &Re = re!(
            r"(?i)\bwhat(?:'s|’s|s| is)? (?:the |today'?s )?(?:day|date)\b|\bqu[eé] (?:d[ií]a|fecha)\b|\bquel(?:le)? (?:jour|date)\b|\bwelche[rsn]? (?:wochen)?(?:tag|datum)\b|\bкак(?:ой|ое) (?:сегодня |завтра |вчера )?(?:день|число)\b|(?:أي|اي|ما) (?:يوم|تاريخ|اليوم)|며칠|무슨 ?요일|何日|何曜日|[几幾]号|[几幾]月[几幾]|(?:星期|礼拜|周)[几幾]"
        );
        // A follow-up keeps the subject: it is short, and has little but the new place or day.
        let follows: &Re = re!(
            r"(?i)^\s*(?:(?:and|what about|how about|y|e|et|und|а|и|و|طيب|و?ماذا عن|و?شو عن|그럼|그러면|じゃあ?|では|那么?)(?:\s+\S+){1,4}|و\S{2,14}|\S{1,12}(?:呢|は|은요?|는요?)(?:\s*어때(?:요)?)?|(?:그럼|그러면|じゃあ?|では|那么?)\s?\S{1,14})\s*[?？؟!.。]*\s*$"
        );
        if capital.is_match(line) {
            Some(Topic::Capital)
        } else if date.is_match(line) {
            Some(Topic::Date)
        } else {
            before.filter(|_| follows.is_match(line))
        }
    }

    /// A question of this kind in a language, written as its engine reads it. English, and Chinese for
    /// dates, keep to the rules of their originals, which have no place for one.
    pub fn question(self, lang: Lang) -> Option<Slot> {
        let (old, question) = match (self, lang) {
            (_, Lang::En) | (Topic::Date, Lang::Zh) => return None,
            (Topic::Capital, Lang::Zh) => ("法国", "法国的首都是哪里"),
            (Topic::Capital, Lang::Ja) => ("フランス", "フランスの首都はどこ"),
            (Topic::Capital, Lang::Ko) => ("프랑스", "프랑스 수도는 어디야"),
            (Topic::Capital, Lang::Es) => ("francia", "cual es la capital de francia"),
            (Topic::Capital, Lang::Fr) => ("france", "quelle est la capitale de france"),
            (Topic::Capital, Lang::De) => ("frankreich", "was ist die hauptstadt von frankreich"),
            (Topic::Capital, Lang::Ru) => ("франция", "какая столица франция"),
            (Topic::Capital, Lang::Ar) => ("فرنسا", "ما هي عاصمه فرنسا"),
            (Topic::Date, Lang::Ja) => ("今日", "今日は何日"),
            (Topic::Date, Lang::Ko) => ("오늘", "오늘 며칠이야"),
            (Topic::Date, Lang::Es) => ("hoy", "que dia es hoy"),
            (Topic::Date, Lang::Fr) => ("aujourd hui", "quel jour est on aujourd hui"),
            (Topic::Date, Lang::De) => ("heute", "welcher tag ist heute"),
            (Topic::Date, Lang::Ru) => ("сегодня", "какой день сегодня"),
            (Topic::Date, Lang::Ar) => ("اليوم", "ما تاريخ اليوم"),
        };
        let kind = if self == Topic::Capital { "country" } else { "day" };
        Some(Slot { kind, old: old.into(), question: question.into() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn follows_the_subject() {
        let after = |lines: &[&str]| lines.iter().fold(None, |topic, line| Topic::after(line, topic));
        assert_eq!(after(&["what's the capital of Australia?"]), Some(Topic::Capital));
        assert_eq!(
            after(&["what's the capital of Australia?", "Et du Canada ?", "그럼 일본은?", "وماذا عن مصر؟", "а Италии?"]),
            Some(Topic::Capital)
        );
        assert_eq!(after(&["今天几号", "und morgen?"]), Some(Topic::Date));
        assert_eq!(after(&["法国的首都是哪里", "I am tired"]), None);
        assert_eq!(after(&["and Japan?"]), None);
    }
}
