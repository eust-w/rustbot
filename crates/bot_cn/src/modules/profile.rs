//! What users say about themselves: remembered, and told back when asked.

use crate::number::{int, to_number, NUM};
use crate::re::Re;
use crate::runtime::{pick, Replies, Reply, Turn, User};

const JOBS: &str =
    "学生|大学生|研究生|高中生|初中生|小学生|博士生|老师|教师|医生|护士|律师|会计|程序员|工程师|设计师|产品经理|销售|客服|\
    司机|厨师|警察|军人|消防员|记者|编辑|作家|画家|歌手|演员|公务员|农民|工人|快递员|外卖员|理发师|摄影师|翻译|\
    运营|前端|后端|测试|架构师|科学家|研究员|教练|导游|自由职业者|全职妈妈|全职爸爸|家庭主妇|老板|创业者|退休人员";
const KIN: &str =
    "女儿|儿子|老婆|妻子|老公|丈夫|妈妈|爸爸|哥哥|姐姐|弟弟|妹妹|爷爷|奶奶|外公|外婆|孩子|男朋友|女朋友|男友|女友|朋友|同桌|同事|室友";
const PETS: &str = "猫|狗|兔子|仓鼠|鹦鹉|乌龟|金鱼|猫咪|狗狗|小猫|小狗|宠物";
const PLACE: &str = r"([^\W\d的了吗呢吧啊有是在,。]{2,8}?)";
const END: &str = "(?=[,。!;~]|$|的?(?:人|工作|上班|上学|读书|生活)|了|呢|啊|呀)";

const FORGOTTEN: &str = "好，关于你的事我都忘掉了。";

/// Something learned from a line.
#[derive(Debug, Clone, PartialEq)]
pub enum Fact {
    Name,
    Surname(String),
    Age(u32),
    City(String),
    Home(String),
    Job(String),
    Birthday(String),
    Other(String, String),
    Pet(String),
    Like(String),
    Dislike(String),
    Allergy(String),
    Note(String),
}

fn add(values: &mut Vec<String>, value: &str) {
    if !values.iter().any(|v| v == value) {
        values.push(value.into());
    }
}

/// Someone's name, by who they are to the user.
fn set_other(user: &mut User, who: &str, name: &str) {
    match user.others.iter_mut().find(|o| o.0 == who) {
        Some(other) => other.1 = name.into(),
        None => user.others.push((who.into(), name.into())),
    }
}

fn is_name(text: &str) -> bool {
    !re!("^(?:了|什么|啥|谁|你|他|她|它|不|的|个|外卖|车|人|到|一|这|那|过|他们|大家|滴滴|出租|没)|什么|怎么|[吗呢]$")
        .is_match(text)
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |c| c.to_ascii_uppercase().to_string() + &chars.as_str().to_ascii_lowercase())
}

/// What a line says about the user, which is also kept in `user`.
fn learn(text: &str, user: &mut User) -> Vec<Fact> {
    let mut learned = Vec::new();
    let named = re!(
        r"(?:我的?名字(?:叫做?|是)|我(?:现在)?(?:叫做?|改名叫)|我是叫|你?(?:可以|就)?(?:叫|喊|称呼)我(?:做|为)?)([\w·]{1,12}?)(?=[,。!;~?]|$|吧|就好|就行|就可以|啊|呀)"
    );
    if let Some(m) = named.search(text).filter(|m| is_name(m.str(1))) {
        let name = m.str(1);
        user.name = Some(if name.is_ascii() { capitalize(name) } else { name.into() });
        learned.push(Fact::Name);
    }
    if let Some(m) = re!(r"我姓([^\W\d])(?=[,。!;~]|$|叫)").search(text) {
        if m.str(1) != "啥" && user.name.is_none() {
            user.surname = Some(m.str(1).into());
            learned.push(Fact::Surname(m.str(1).into()));
        }
    }
    let aged = re!("我(?:今年|现在|已经|都|刚满|刚|快)*(%s)岁|我今年(%s)(?=[,。!;~]|$|了)", NUM, NUM);
    if let Some(age) = aged.search(text).and_then(|m| to_number(m.either(2, 1))).filter(|n| *n < int(130)) {
        let age = age.to_integer().try_into().unwrap_or(0);
        user.age = Some(age);
        learned.push(Fact::Age(age));
    }
    let lives = re!("我(?:现在|目前)?(?:家)?(?:住在|定居在|家住|住)%s%s", PLACE, END)
        .search(text)
        .or_else(|| re!("我(?:现在|目前)?在%s(?:工作|上班|上学|读书|生活|定居|住)", PLACE).search(text));
    if let Some(m) = lives.filter(|m| !re!("什么|哪|公司|家里|学校").is_match(m.str(1))) {
        user.city = Some(m.str(1).into());
        learned.push(Fact::City(m.str(1).into()));
    }
    let from = re!("我(?:是|来自|老家在|老家是|从小在)%s(?:人|长大)(?=[,。!;~]|$|啊|呀)", PLACE)
        .search(text)
        .or_else(|| re!("我(?:来自|老家在|老家是)%s%s", PLACE, END).search(text));
    if let Some(m) = from.filter(|m| !re!("什么|哪|好|坏|个|男|女|老|大").is_match(m.str(1))) {
        user.home = Some(m.str(1).into());
        learned.push(Fact::Home(m.str(1).into()));
    }
    let works = re!(
        r"我(?:现在|目前)?(?:是|是个|是一名|是一个|是一位|当|做)(?:名|个|一名|一个|一位)?((?:[^\W\d的了吗呢,。]{0,6}?)(?:%s))%s",
        JOBS,
        END
    );
    if let Some(m) = works.search(text).filter(|m| !m.str(1).starts_with('不')) {
        user.job = Some(m.str(1).into());
        learned.push(Fact::Job(m.str(1).into()));
    }
    if let Some(m) =
        re!("我(?:的)?生日(?:是|在)?(?:农历)?(%s)月(%s)", NUM, NUM).search(text).filter(|m| !m.text().contains("农历"))
    {
        if let (Some(month), Some(day)) = (to_number(m.str(1)), to_number(m.str(2))) {
            if (int(1)..=int(12)).contains(&month) && (int(1)..=int(31)).contains(&day) {
                let birthday = format!("{}月{}日", month.to_integer(), day.to_integer());
                user.birthday = Some(birthday.clone());
                learned.push(Fact::Birthday(birthday));
            }
        }
    }
    let called = re!(r"我(?:家|的)?的?(%s|%s)(?:的名字)?(?:叫做?|名叫|是叫)([\w·]{1,8}?)(?=[,。!;~]|$|啊|呀)", KIN, PETS);
    for m in called.find_all(text).iter().filter(|m| is_name(m.str(2))) {
        set_other(user, m.str(1), m.str(2));
        learned.push(Fact::Other(m.str(1).into(), m.str(2).into()));
    }
    let keeps = re!(
        r"我(?:家)?(?:养了|养着|有)(?:%s)?[只条个]?((?:%s))(?:,?(?:它|他|她)?(?:叫做?|名叫)([\w·]{1,8}?)(?=[,。!;~]|$|啊|呀))?",
        NUM,
        PETS
    );
    if let Some(m) = keeps.search(text) {
        user.pet = Some(m.str(1).into());
        learned.push(Fact::Pet(m.str(1).into()));
        if let Some(name) = m.get(2).filter(|n| is_name(n)) {
            set_other(user, m.str(1), name);
        }
    }
    let likes = re!(
        "我(?:也|很|最|特别|非常|超级?|挺|比较|真的|还)*(不喜欢|讨厌|不爱|喜欢|爱|热爱)([^,。!?;]{1,12}?)(?=[,。!;~]|$|了$|啊$|呀$)"
    );
    if let Some(m) = likes.search(text).filter(|m| !re!("^(?:你|他|她|上|的|了)|什么|哪|吗|怎么|谁").is_match(m.str(2)))
    {
        let thing = m.str(2);
        let bad = ["不喜欢", "讨厌", "不爱"].contains(&m.str(1));
        let (now, before) = if bad { (&mut user.dislikes, &mut user.likes) } else { (&mut user.likes, &mut user.dislikes) };
        add(now, thing);
        before.retain(|t| t != thing);
        learned.push(if bad { Fact::Dislike(thing.into()) } else { Fact::Like(thing.into()) });
    }
    if let Some(m) = re!("我对([^,。!?]{1,8}?)过敏").search(text).filter(|m| !re!("什么|啥").is_match(m.str(1))) {
        add(&mut user.allergies, m.str(1));
        learned.push(Fact::Allergy(m.str(1).into()));
    }
    let noted = re!("(?:请|帮我|你要|你)?(?:记住|记一下|记下来?|记得)[,:]?(.{2,60})").at_start(text);
    if let Some(m) = noted.filter(|m| learned.is_empty() && !re!("[?吗]|什么|了没").is_match(m.str(1))) {
        let note = m.str(1).trim_end_matches(['。', '!']);
        add(&mut user.notes, note);
        learned.push(Fact::Note(note.into()));
    }
    learned
}

/// Learn from a line sentence by sentence, leaving out the questions: of 「我叫小明，你叫什么？」 only the
/// first half is about the user.
pub fn observe(turn: &mut Turn) {
    let n = &turn.n;
    if re!("[?]|吗$|什么|谁").is_match(n) && !re!("[,。!;]").is_match(n) {
        return;
    }
    let mut parts = re!("(?<=[,。!;?])").split(n);
    if n.contains('我') {
        // 「我叫小明，今年28岁，在杭州工作」: the later parts leave out the 我.
        for part in parts.iter_mut().skip(1) {
            *part = re!(
                "^(?=(?:今年|现在|目前|住在?|在[^,。]{2,8}(?:工作|上班|上学|读书|生活)|来自|是|喜欢|讨厌|养了|对.{1,8}过敏))"
            )
            .replace(part, |_| "我".into());
        }
    }
    let told: String = parts.into_iter().filter(|p| !re!("[?]|吗[,。!;]?$|什么|谁").is_match(p)).collect();
    turn.learned = learn(&told, &mut turn.memory.user);
    // A note keeps the case it was written in: 「停在B2层」 is not to become 「b2层」.
    if let [Fact::Note(_), ..] = turn.learned[..] {
        if let Some(note) = turn.memory.user.notes.last_mut() {
            let lower = turn.raw.to_lowercase();
            if let Some(at) = lower.find(note.as_str()) {
                let from = lower[..at].chars().count();
                *note = turn.raw.chars().skip(from).take(note.chars().count()).collect();
                turn.learned = vec![Fact::Note(note.clone())];
            }
        }
    }
}

/// The answer when the user asks what they have said, if they do.
fn recall(turn: &Turn) -> Option<String> {
    let user = &turn.memory.user;
    let has = |p: &Re| turn.has(p);
    let tell = |fact: &Option<String>, before: &str, after: &str, unknown: &str| {
        Some(fact.as_ref().map_or(unknown.into(), |f| format!("{before}{f}{after}")))
    };
    let list = |facts: &[String]| (!facts.is_empty()).then(|| facts.join("、"));
    if has(re!("(?:我叫什么|我的名字(?:是什么|叫什么|是啥)|我是谁|我叫啥|记得我(?:的名字|叫什么|是谁))"))
    {
        if user.name.is_none() && user.surname.is_some() {
            return tell(&user.surname, "你说过你姓", "，全名还没告诉我。", "");
        }
        return tell(&user.name, "你叫", "。", "你还没告诉我你的名字，怎么称呼你？");
    }
    if has(re!("我(?:今年)?(?:多大|几岁|多少岁)")) {
        return tell(&user.age.map(|a| a.to_string()), "你说过你", "岁。", "你还没告诉我你的年龄。");
    }
    if has(re!("我(?:家)?(?:现在)?(?:住在?哪|住什么地方|在哪(?:里|儿)?(?:住|工作|上班|生活))")) {
        return tell(&user.city, "你说你在", "。", "你还没说过你住在哪里。");
    }
    if has(re!("我(?:是哪(?:里|儿)?人|老家在哪|来自哪)")) {
        return tell(&user.home, "你是", "人。", "你还没说过你是哪里人。");
    }
    if has(re!("我(?:是)?(?:做什么工作|做什么的|干什么的|的工作是什么|的职业是什么|是干嘛的)")) {
        return tell(&user.job, "你说你是", "。", "你还没说过你的工作。");
    }
    if has(re!("我(?:的)?生日(?:是)?(?:什么时候|哪天|几号|几月|多少)")) {
        return tell(&user.birthday, "你的生日是", "。", "你还没告诉我你的生日。");
    }
    if has(re!("我(?:不喜欢|讨厌)(?:什么|啥|吃什么)")) {
        return tell(&list(&user.dislikes), "你说过不喜欢", "。", "你还没说过不喜欢什么。");
    }
    if has(re!("我(?:最)?(?:喜欢|爱)(?:什么|啥|吃什么|吃啥|干什么|做什么|看什么|玩什么)")) {
        return tell(&list(&user.likes), "你说过喜欢", "。", "你还没说过喜欢什么，说来听听？");
    }
    if let Some(m) = re!("我不?(?:喜欢|讨厌|爱)(.{1,12}?)[吗么]$").search(&turn.t).filter(|_| !turn.t.contains('你')) {
        let thing = m.str(1);
        let is_in = |list: &[String]| list.iter().any(|t| t == thing);
        return Some(if is_in(&user.likes) {
            format!("你说过你喜欢{thing}。")
        } else if is_in(&user.dislikes) {
            format!("你说过你不喜欢{thing}。")
        } else {
            format!("你没跟我说过喜不喜欢{thing}。")
        });
    }
    if has(re!("我对(?:什么|啥)过敏")) {
        return tell(&list(&user.allergies), "你说过对", "过敏。", "你没说过对什么过敏。");
    }
    if has(re!("我(?:养了?什么|有什么宠物|的宠物是什么)")) {
        return tell(&user.pet, "你说你养了", "。", "你还没说过养宠物的事。");
    }
    if has(re!(
        "(?:你)?(?:还)?(?:记得我(?:什么|哪些|说过什么)|知道我(?:什么|哪些)|了解我(?:什么|多少)|让你记(?:住|得)?(?:了)?什么|记住了什么)"
    )) {
        return Some(everything(user));
    }
    if has(re!("^(?:请)?(?:忘(?:了|掉|记)我|把我忘了|清除记忆|忘掉我说的|忘掉一切)")) {
        return Some(FORGOTTEN.into());
    }
    let who = re!("我(?:家)?的?(%s|%s)(?:的名字)?(?:叫什么|叫啥|是谁)", KIN, PETS).search(&turn.t)?;
    let who = who.str(1);
    let last = |s: &str| s.chars().next_back();
    // 「我的猫」 may have been told as 「小猫」.
    let same = user.others.iter().find(|o| o.0 == who);
    let alike = || user.others.iter().find(|o| last(&o.0) == last(who) && re!("%s", PETS).is_match(&o.0));
    let name = same.or_else(alike).map(|o| o.1.clone());
    tell(&name, &format!("你说过{who}叫"), "。", &format!("你还没告诉我{who}叫什么。"))
}

fn everything(user: &User) -> String {
    let age = user.age.map(|a| format!("{a}岁"));
    let others: Vec<String> = user.others.iter().map(|(who, name)| format!("{who}叫{name}")).collect();
    let or_empty = |fact: &Option<String>| fact.clone().unwrap_or_default();
    let facts = [
        ("名字", or_empty(&user.name)),
        ("年龄", or_empty(&age)),
        ("所在地", or_empty(&user.city)),
        ("老家", or_empty(&user.home)),
        ("职业", or_empty(&user.job)),
        ("生日", or_empty(&user.birthday)),
        ("宠物", or_empty(&user.pet)),
        ("喜欢", user.likes.join("、")),
        ("不喜欢", user.dislikes.join("、")),
        ("过敏", user.allergies.join("、")),
        ("家人朋友", others.join("、")),
        ("备忘", user.notes.join("；")),
    ];
    let known: Vec<String> = facts.iter().filter(|f| !f.1.is_empty()).map(|(key, value)| format!("{key}：{value}")).collect();
    if known.is_empty() {
        "你还没跟我说过自己的事，我什么都没记。".into()
    } else {
        format!("我记得这些——{}。", known.join("；"))
    }
}

/// What to say to the first thing learned.
fn acknowledge(turn: &Turn, fact: &Fact) -> String {
    let user = &turn.memory.user;
    match fact {
        Fact::Name => {
            let name = user.name.as_deref().unwrap_or_default();
            let options = ["%s，你好！很高兴认识你。今天想聊点什么？", "记住了，%s。有什么我能帮上忙的？"];
            let reply = pick(&options, turn.memory).replace("%s", name);
            if turn.learned.len() > 1 {
                format!("{name}，你好！你说的我都记下了。")
            } else {
                reply
            }
        }
        Fact::Surname(name) => format!("记住了，你姓{name}。全名怎么称呼？"),
        Fact::Age(age) => format!("{age}岁，记下了。"),
        Fact::City(city) => format!("在{city}啊，记下了。那边生活还习惯吗？"),
        Fact::Home(home) => format!("{home}人，记住了。家乡有什么好吃的推荐？"),
        Fact::Job(job) => format!("{job}，记下了。平时忙不忙？"),
        Fact::Birthday(day) => format!("{day}，记住了，到时候记得给自己过一个。"),
        Fact::Other(who, name) => format!("{who}叫{name}，记住了。"),
        Fact::Pet(pet) => match user.others.iter().find(|o| o.0 == *pet) {
            Some((_, name)) => format!("{name}，名字真好听，记住了。它平时调皮吗？"),
            None => format!("养了{pet}啊，叫什么名字？"),
        },
        Fact::Like(thing) => {
            let options = ["喜欢%s啊，记下了。是从什么时候开始喜欢的？", "%s不错啊！最喜欢它哪一点？"];
            pick(&options, turn.memory).replace("%s", thing)
        }
        Fact::Dislike(thing) => format!("好，记住你不喜欢{thing}了。"),
        Fact::Allergy(thing) => format!("记住了，你对{thing}过敏。买东西、点菜时记得看配料。"),
        Fact::Note(note) => format!("记住了：{note}。"),
    }
}

pub fn respond(turn: &mut Turn) -> Replies {
    if let Some(reply) = recall(turn) {
        if reply == FORGOTTEN {
            turn.memory.user = User::default();
        }
        return Reply::new(520, reply).only();
    }
    let Some(fact) = turn.learned.first().filter(|_| !turn.question || turn.core.contains("你呢")) else {
        return Ok(vec![]);
    };
    let mut reply = acknowledge(turn, fact);
    if turn.t.contains("你呢") {
        reply += "我叫 PyBot，是个靠规则聊天的程序。";
    }
    // 「我喜欢……」 gives way to a more particular answer; a name does not.
    let small_talk = matches!(fact, Fact::Like(_) | Fact::Dislike(_) | Fact::Pet(_));
    Reply::new(if small_talk { 330 } else { 510 }, reply).only()
}
