//! Everyday words between the languages of `data/words.txt`.

use rules::runtime::{Replies, Reply, Turn};

use crate::pack::Pack;

pub fn respond(pack: &Pack, turn: &mut Turn) -> Replies {
    let same = |forms: &str, word: &str| forms.split('/').any(|f| pack.fold(f) == word);
    let first = |forms: &'static str| forms.split('/').next().unwrap_or(forms);
    // The groups come in the order the language puts them in.
    for pattern in pack.patterns("words.ask") {
        let Some(m) = pattern.re.search(&turn.n) else { continue };
        let word_first = pattern.source.find("{w}") < pattern.source.find("{l}");
        let (word, name) = if word_first { (m.str(1), m.str(2)) } else { (m.str(2), m.str(1)) };
        let Some((code, _, shown)) = pack.languages.iter().find(|l| l.1.full(name).is_some()) else { continue };
        let column = pack.column(code).expect("a column of the table");
        let word = word.trim();
        let row = pack.words().find(|(own, _)| same(own, word));
        let (score, text) = match row {
            Some((own, row)) => {
                let written = own.split('/').find(|f| pack.fold(f) == word).unwrap_or(word);
                (580, pack.tell(turn, "words.is", &[("word", written), ("language", shown), ("answer", first(row[column]))]))
            }
            None => (150, pack.tell(turn, "words.none", &[("word", &pack.original(turn, word))])),
        };
        return Reply::new(score, text).slot("word", word, &turn.n.clone()).only();
    }
    if let Some(m) = pack.find("words.meaning", &turn.n) {
        let word = m.str(1).trim();
        let row = pack.words().find(|(own, row)| row.iter().any(|w| w != own && same(w, word)));
        if let Some((own, _)) = row {
            let written = pack.original(turn, word);
            let text = pack.tell(turn, "words.means", &[("word", &written), ("answer", first(own))]);
            return Reply::new(580, text).slot("word", word, &turn.n.clone()).only();
        }
    }
    Ok(vec![])
}
