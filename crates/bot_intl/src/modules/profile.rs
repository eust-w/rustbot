//! What the user says about themselves, remembered for as long as the conversation lasts.

use num_traits::ToPrimitive;
use rules::re::Caps;
use rules::runtime::{add, Fact, Replies, Reply, Turn, User};

use crate::pack::{read, Pack};
use crate::text;

/// What a pattern found, if it is short enough to be a name or a thing rather than half a story.
fn told(pack: &Pack, turn: &Turn, m: &Caps, group: usize, words: usize) -> Option<String> {
    let part = m.str(group).trim();
    let ok = !part.is_empty()
        && part.split(' ').count() <= words
        && pack.patterns("name.not").iter().all(|p| p.re.full(part).is_none());
    ok.then(|| pack.original(turn, part))
}

/// The name in "I am Ana", which could as well be "I am tired". A common name is one, whatever follows it;
/// another needs its capitals, and to be all there is.
fn introduced(pack: &Pack, turn: &Turn, part: &str) -> Option<String> {
    let m = pack.find("name.am", part)?;
    let words: Vec<&str> = m.str(1).split_whitespace().take(4).collect();
    let shouted = !turn.raw.contains(char::is_lowercase);
    let capitals = |n: usize| {
        let written = pack.original(turn, &words[..n].join(" "));
        !shouted && written.split([' ', '-', '\'', '’']).all(|w| w.starts_with(char::is_uppercase))
    };
    let known = words.first().is_some_and(|w| pack.is_name(w));
    if known {
        let long = (2..=words.len().min(3)).take_while(|n| capitals(*n) || pack.is_name(words[n - 1])).last().unwrap_or(1);
        return Some(pack.original(turn, &words[..long].join(" ")));
    }
    let whole = words.join(" ");
    let other = |key: &str| pack.patterns(key).iter().any(|p| p.re.full(&whole).is_some());
    let named = (1..=3).contains(&words.len()) && capitals(words.len());
    (named && !other("name.not") && !other("name.other") && !pack.has("job.tell", m.text())).then(|| pack.original(turn, &whole))
}

/// Learn from a line sentence by sentence, leaving out the questions.
pub fn observe(pack: &Pack, turn: &mut Turn) {
    let parts = re!("(?<=[.!?])(?!\\d)|(?=¿)").split(&turn.n);
    let mut learned = Vec::new();
    let mut user = turn.memory.user.clone();
    // Of "I am Ana, and you?" what comes before the question counts.
    let told_part =
        |p: &'_ String| if p.contains('?') { p.rsplit_once(',').map(|(before, _)| before.to_string()) } else { Some(p.clone()) };
    for part in parts.iter().filter_map(told_part) {
        let part = part.trim();
        if pack.has("question", &text::bare(part)) {
            continue;
        }
        let one = |key: &str, words: usize| pack.find(key, part).and_then(|m| told(pack, turn, &m, 1, words));
        if let Some(name) = one("name.tell", 3).or_else(|| introduced(pack, turn, part)) {
            user.name = Some(text::name(&name));
            learned.push(Fact::Name);
        }
        if let Some(m) = pack.find("other.tell", part) {
            if let (Some(who), Some(name)) = (told(pack, turn, &m, 1, 2), told(pack, turn, &m, 2, 3)) {
                let name = text::name(&name);
                user.set_other(&who, &name);
                learned.push(Fact::Other(who, name));
            }
        }
        let age = pack.find("age.tell", &pack.figures(part)).and_then(|m| read(m.str(1)).to_integer().to_u32());
        if let Some(age) = age.filter(|a| (3..=120).contains(a)) {
            user.age = Some(age);
            learned.push(Fact::Age(age));
        }
        if let Some(city) = one("city.tell", 4) {
            let city = text::name(&city);
            user.city = Some(city.clone());
            learned.push(Fact::City(city));
        }
        if let Some(job) = one("job.tell", 4) {
            user.job = Some(job.clone());
            learned.push(Fact::Job(job));
        }
        if let Some(thing) = one("allergy.tell", 5) {
            add(&mut user.allergies, &thing);
            learned.push(Fact::Allergy(thing));
        }
        if let Some(thing) = one("dislike.tell", 6) {
            add(&mut user.dislikes, &thing);
            user.likes.retain(|t| *t != thing);
            learned.push(Fact::Dislike(thing));
        } else if let Some(thing) = one("like.tell", 6) {
            add(&mut user.likes, &thing);
            user.dislikes.retain(|t| *t != thing);
            learned.push(Fact::Like(thing));
        }
        if learned.is_empty() {
            if let Some(note) = one("note.tell", 14) {
                add(&mut user.notes, &note);
                learned.push(Fact::Note(note));
            }
        }
    }
    turn.memory.user = user;
    turn.learned = learned;
}

fn everything(pack: &Pack, turn: &Turn) -> String {
    let user = &turn.memory.user;
    let others: Vec<String> = user.others.iter().map(|(who, name)| format!("{who} – {name}")).collect();
    let facts = [
        user.name.clone().unwrap_or_default(),
        user.age.map_or(String::new(), |a| a.to_string()),
        user.city.clone().unwrap_or_default(),
        user.job.clone().unwrap_or_default(),
        pack.commas(&user.likes),
        pack.commas(&user.dislikes),
        pack.commas(&user.allergies),
        pack.commas(&others),
        pack.commas(&user.notes),
    ];
    let labels = pack.list("all.labels");
    assert_eq!(labels.len(), facts.len(), "all.labels");
    let known: Vec<String> =
        labels.iter().zip(&facts).filter(|f| !f.1.is_empty()).map(|(l, f)| format!("{l}{}{f}", pack.colon())).collect();
    if known.is_empty() {
        pack.tell(turn, "all.none", &[])
    } else {
        pack.tell(turn, "all.is", &[("facts", &known.join(" / "))])
    }
}

/// The answer when the user asks what they have said, if they do.
fn recall(pack: &Pack, turn: &Turn) -> Option<String> {
    let user = &turn.memory.user;
    if let Some(m) = pack.find("other.ask", &turn.t) {
        let who = m.str(1).trim();
        let known = user.others.iter().find(|o| pack.fold(&o.0) == who);
        if let Some((who, name)) = known {
            return Some(pack.tell(turn, "other.is", &[("who", who), ("name", name)]));
        }
        if who.split(' ').count() <= 2 {
            return Some(pack.tell(turn, "other.none", &[("who", &pack.original(turn, who))]));
        }
    }
    let list = |facts: &[String]| (!facts.is_empty()).then(|| pack.commas(facts));
    let facts = [
        ("name", user.name.clone()),
        ("age", user.age.map(|a| a.to_string())),
        ("city", user.city.clone()),
        ("job", user.job.clone()),
        ("allergy", list(&user.allergies)),
        ("dislike", list(&user.dislikes)),
        ("like", list(&user.likes)),
    ];
    // "What is my name, and where do I live?" asks for both.
    let answer = |(key, fact): (&str, Option<String>)| {
        pack.has(&format!("{key}.ask"), &turn.t).then(|| match fact {
            Some(fact) => pack.tell(turn, &format!("{key}.is"), &[("x", &fact)]),
            None => pack.tell(turn, &format!("{key}.none"), &[]),
        })
    };
    let answers: Vec<String> = facts.into_iter().filter_map(answer).collect();
    if !answers.is_empty() {
        return Some(answers.join(" "));
    }
    pack.has("all.ask", &turn.t).then(|| everything(pack, turn))
}

pub fn respond(pack: &Pack, turn: &mut Turn) -> Replies {
    if pack.has("forget.ask", &turn.t) {
        turn.memory.user = User::default();
        return Reply::new(530, pack.tell(turn, "forget.done", &[])).only();
    }
    if let Some(reply) = recall(pack, turn) {
        return Reply::new(520, reply).only();
    }
    let Some(fact) = turn.learned.first() else {
        return Ok(vec![]);
    };
    let name = turn.memory.user.name.clone().unwrap_or_default();
    let (key, x) = match fact {
        Fact::Name => ("name.told", name),
        Fact::Age(age) => ("age.told", age.to_string()),
        Fact::City(city) => ("city.told", city.clone()),
        Fact::Job(job) => ("job.told", job.clone()),
        Fact::Allergy(thing) => ("allergy.told", thing.clone()),
        Fact::Like(thing) => ("like.told", thing.clone()),
        Fact::Dislike(thing) => ("dislike.told", thing.clone()),
        Fact::Note(note) => ("note.told", note.clone()),
        Fact::Other(who, name) => {
            return Reply::new(510, pack.tell(turn, "other.told", &[("who", who), ("name", name)])).only();
        }
        _ => return Ok(vec![]),
    };
    // What the user likes gives way to a more particular answer; a name does not.
    let score = if matches!(fact, Fact::Like(_) | Fact::Dislike(_)) { 250 } else { 510 };
    Reply::new(score, pack.tell(turn, key, &[("x", &x)])).only()
}
