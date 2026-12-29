//! What users say about themselves: remembered, and told back when asked.

use crate::number::{small, NUM};
use crate::re::Re;
use crate::runtime::{add, pick, Fact, Replies, Reply, Turn, User};

const I: &str = "(?:私|わたし|わたくし|僕|ぼく|俺|おれ|あたし|うち|自分)";
const JOBS: &str = "大学生|高校生|中学生|小学生|大学院生|学生|教師|先生|医師|医者|看護師|介護士|保育士|弁護士|会計士|税理士|エンジニア|プログラマー?|デザイナー|\
    会社員|公務員|営業|事務|店員|料理人|シェフ|パティシエ|美容師|警察官|消防士|自衛官|記者|編集者|作家|漫画家|画家|歌手|俳優|農家|漁師|大工|運転手|\
    研究者|科学者|通訳|翻訳者|写真家|カメラマン|薬剤師|獣医|建築士|自営業|フリーランス|フリーター|主婦|主夫|専業主婦|専業主夫|無職|パート|社長|経営者|駅員|パイロット";
const KIN: &str = "娘|息子|妻|夫|奥さん|旦那|お?母さん|お?父さん|母|父|お?兄ちゃん|お?姉ちゃん|兄|姉|弟|妹|祖父|祖母|おじいちゃん|おばあちゃん|子供|子ども|彼氏|彼女|友達|友だち|親友|同僚|上司";
const PETS: &str = "猫|ねこ|ネコ|犬|いぬ|イヌ|うさぎ|ウサギ|ハムスター|インコ|亀|カメ|金魚|鳥|小鳥|文鳥|フェレット|熱帯魚|ペット";
/// Common surnames: 「私は田中です」 is a name, but 「私は元気です」 is not.
const SURNAMES: &str = "佐藤|鈴木|高橋|田中|伊藤|渡辺|渡邊|山本|中村|小林|加藤|吉田|山田|佐々木|山口|松本|井上|木村|林|斎藤|斉藤|清水|山崎|森|池田|橋本|阿部|石川|山下|\
    中島|石井|小川|前田|岡田|長谷川|藤田|後藤|近藤|村上|遠藤|青木|坂本|福田|太田|西村|藤井|金子|岡本|藤原|三浦|中野|中川|原田|松田|竹内|小野|田村|中山|和田|石田|森田|上田|\
    原|内田|柴田|酒井|宮崎|横山|高木|安藤|宮本|大野|小島|谷口|今井|工藤|高田|増田|丸山|杉山|村田|大塚|新井|小山|平野|藤本|河野|上野|野口|武田|松井|千葉|菅原|岩崎|久保|木下|佐野|野村|松尾|市川|菊地|菊池|桜井|王|李|張|陳|劉";
const END: &str = "(?=[、。!~]|$)";
const COPULA: &str = "(?:です|だよ|だ|である|でーす|なんです|なんだ|っす)?(?:よ|ね|けど|が)?";

const FORGOTTEN: &str = "分かりました。あなたについて覚えたことは、全部忘れました。";

fn is_name(text: &str) -> bool {
    !re!("^(?:何|なに|なん|だれ|誰|どう|まだ|ない|秘密|内緒|その|この|あの|ここ|それ|これ|もう|ちょっと)|[?]|ですか|ない$|思|言|かな|[はがをに]$").is_match(text)
}

fn capitalize(text: &str) -> String {
    let mut chars = text.chars();
    chars.next().map_or(String::new(), |c| c.to_ascii_uppercase().to_string() + chars.as_str())
}

/// What a line says about the user, which is also kept in `user`.
fn learn(text: &str, user: &mut User) -> Vec<Fact> {
    let mut learned = Vec::new();
    const NAME: &str = r"([\w・]{1,12}?)";
    let named = re!("(?:%sの|(?<!の))お?名前は%s(?:と|って)?(?:です|だよ|だ|いいます|言います|申します|いう|言う)?(?:よ|ね|けど)?%s", I, NAME, END)
        .search(text)
        .or_else(|| re!("(?:^|[、。!])(?:%sは|%s、)?%s(?:と|って)(?:いいます|言います|申します|呼んで|よんで)", I, I, NAME).search(text))
        .or_else(|| {
            re!(r"%sは((?:%s)[\w]{0,4}?|[\u4e00-\u9fff]{1,3}(?:太郎|次郎|一郎|郎|美|香|奈|介|斗|翔)|[ァ-ヶー・]{2,10}|[a-z]{2,12})(?:です|だよ|でーす)(?:よ|ね)?%s", I, SURNAMES, END)
                .search(text)
                .filter(|m| !re!("^(?:%s)$|オタク|ファン|バイト|リーダー|クリスチャン|アメリカ|ニート|ダイエット|サラリーマン|ハーフ|ok|グー|パー|チョキ", JOBS).is_match(m.str(1)))
        });
    if let Some(m) = named.filter(|m| is_name(m.str(1))) {
        user.name = Some(if m.str(1).is_ascii() { capitalize(m.str(1)) } else { m.str(1).into() });
        learned.push(Fact::Name);
    }
    let aged = re!(
        "%s(?:は|も)?(?:今|今年|もう|まだ|今年で)?、?(%s)(?:歳|才)|(?:^|^(?:.*[、。!])?%sは[^、。!]{1,12}(?:です|と申します|といいます)[、。!])(?:今|今年|もう|今年で)?(%s)(?:歳|才)%s%s",
        I,
        NUM,
        I,
        NUM,
        COPULA,
        END
    );
    if let Some(age) = aged.search(text).and_then(|m| small(m.either(1, 2))).filter(|n| (0..130).contains(n)) {
        user.age = Some(age as u32);
        learned.push(Fact::Age(age as u32));
    }
    const PLACE: &str = "([^、。!?はがをにで]{2,10}?)";
    if let Some(m) = re!("(?:%sは|^|[、。])(?:今は?|現在)?、?%sに(?:住んで|すんで|暮らして|引っ越し)", I, PLACE)
        .search(text)
        .filter(|m| is_name(m.str(1)) && !re!("一緒|一人|どこ").is_match(m.str(1)))
    {
        user.city = Some(m.str(1).into());
        learned.push(Fact::City(m.str(1).into()));
    }
    let from =
        re!("%sは%s(?:の)?(?:出身|生まれ|育ち)|^%sの?出身|出身は%s(?:です|だよ|だ)?%s", I, PLACE, PLACE, PLACE, END).search(text);
    if let Some(m) = from.filter(|m| !re!("年|月|日|どこ").is_match(m.text())) {
        let home = m.get(1).or(m.get(2)).unwrap_or(m.str(3));
        user.home = Some(home.into());
        learned.push(Fact::Home(home.into()));
    }
    let works = re!("(?:%sは|仕事は|職業は)([^、。はがをに]{0,8}?(?:%s))%s%s|([^、。はがをで]{0,6}?(?:%s))(?:をして(?:い)?(?:る|ます)|として働いて)", I, JOBS, COPULA, END, JOBS);
    if let Some(m) = works.search(text) {
        let job = &re!("^.*歳の").remove(m.either(1, 2));
        user.job = Some(job.into());
        learned.push(Fact::Job(job.clone()));
    }
    if let Some(m) = re!("(?:%sの)?誕生日は(%s)月(%s)日", I, NUM, NUM)
        .search(text)
        .filter(|m| !text[..text.find(m.text()).unwrap_or(0)].ends_with('の'))
    {
        if let (Some(month @ 1..=12), Some(day @ 1..=31)) = (small(m.str(1)), small(m.str(2))) {
            let birthday = format!("{month}月{day}日");
            user.birthday = Some(birthday.clone());
            learned.push(Fact::Birthday(birthday));
        }
    }
    let called = re!(r"(?:%sの|うちの)?(%s|%s)の名前は([\w・]{1,8}?)(?:です|だよ|だ|と?いいます)?%s", I, KIN, PETS, END);
    for m in called.find_all(text).iter().filter(|m| is_name(m.str(2))) {
        user.set_other(m.str(1), m.str(2));
        learned.retain(|f| *f != Fact::Name);
        learned.push(Fact::Other(m.str(1).into(), m.str(2).into()));
    }
    if let Some(m) = re!("(%s)を?(?:%s匹|%s羽)?(?:を)?(?:飼って|かって)(?:い)?(?:る|ます)", PETS, NUM, NUM).search(text)
    {
        user.pet = Some(m.str(1).into());
        learned.push(Fact::Pet(m.str(1).into()));
    }
    let likes = re!("(?:^|[、。!]|%s(?:は|も|、)?)(?:特に|とても|すごく|本当に)?([^、。!?はが]{1,12}?)(?:が|は)(?:とても|すごく|大|一番|あまり|本当に)*(大好き|好きじゃない|好きではない|好き|嫌い|きらい|苦手|大嫌い)(?:です|だ|なんです|なんだ)?(?:よ|ね)?%s", I, END);
    if let Some(m) = likes
        .search(text)
        .filter(|m| !re!("^(?:%s|何|なに|誰|だれ|あなた|君|彼|彼女|それ|これ|あれ|の方)$|の方$", I).is_match(m.str(1)))
    {
        let thing = m.str(1);
        let bad = re!("嫌|きらい|苦手|じゃ|では").is_match(m.str(2));
        let (now, before) = if bad { (&mut user.dislikes, &mut user.likes) } else { (&mut user.likes, &mut user.dislikes) };
        add(now, thing);
        before.retain(|t| t != thing);
        learned.push(if bad { Fact::Dislike(thing.into()) } else { Fact::Like(thing.into()) });
    }
    if let Some(m) =
        re!("(?:^|[、。!]|%s(?:は|、)?)([^、。!?はがの]{1,8}?)の?アレルギー(?:が|です|だ|持ち|なんです|なので)", I).search(text)
    {
        add(&mut user.allergies, m.str(1));
        learned.push(Fact::Allergy(m.str(1).into()));
    }
    let noted = re!("^(.{2,60}?)(?:って|と|こと)?を?、?(?:覚えて(?:おいて|て|おいてね|おいてください)?|メモして(?:おいて)?|メモしといて|覚えといて)(?:ください|ね|よ)?[。!]*$");
    if let Some(m) = noted.search(text).filter(|m| learned.is_empty() && !re!("^(?:私|僕|俺|何|これ|それ)").is_match(m.str(1)))
    {
        add(&mut user.notes, m.str(1));
        learned.push(Fact::Note(m.str(1).into()));
    }
    learned
}

/// Learn from a line sentence by sentence, leaving out the questions.
pub fn observe(turn: &mut Turn) {
    let parts = re!("(?<=[。!?])").split(&turn.n);
    let told: String = parts
        .into_iter()
        .filter(|p| !re!("[?]|(?:ですか|ますか|でしょうか|だっけ|かな)。?$|何|誰|だれ|どこ|いつ").is_match(p))
        .collect();
    turn.learned = learn(&told, &mut turn.memory.user);
}

/// The answer when the user asks what they have said, if they do.
fn recall(turn: &Turn) -> Option<String> {
    let user = &turn.memory.user;
    let has = |p: &Re| turn.has(p);
    let tell = |fact: Option<String>, after: &str, unknown: &str| fact.map_or(unknown.into(), |f| format!("{f}{after}"));
    let list = |facts: &[String]| (!facts.is_empty()).then(|| facts.join("、"));
    let asks = re!("何|なに|なん|誰|だれ|どこ|いつ|いくつ|覚えて|おぼえて|分かる|わかる|知って|言って|教えて|は$|[きいか手]$");
    if !has(asks) && !has(re!("忘れて|わすれて|何歳")) {
        return None;
    }
    if has(re!("^(?:全部|私のこと(?:は|を)?|今までのこと(?:は|を)?|覚えたこと(?:は|を)?|僕のこと(?:は|を)?|俺のこと(?:は|を)?|全て)*(?:忘れて|わすれて)(?:ください|ね|よ)?$")) {
        return Some(FORGOTTEN.into());
    }
    if let Some(m) = re!("(?:%sの|うちの|^)(%s|%s)の?名前", I, KIN, PETS).search(&turn.t) {
        let who = m.str(1);
        let name = user.others.iter().find(|o| o.0 == who).map(|o| o.1.clone());
        return Some(name.map_or(format!("{who}の名前は、まだ聞いていません。"), |n| {
            format!("{who}の名前は{n}だと聞きました。")
        }));
    }
    // 「私の名前と仕事、覚えてる？」 asks for both.
    let named = has(re!("%sの(?:.{1,8}と)?名前|%s(?:は|って|が)(?:誰|だれ)", I, I));
    let mine = has(re!("%sの(?:名前|年齢|歳|年|仕事|職業|出身|故郷|誕生日|住)", I));
    let also = |p: &Re| mine && has(p);
    let asked = [
        named.then(|| tell(user.name.clone(), "さん、ですね。", "まだお名前を聞いていません。何とお呼びすればいいですか？")),
        (has(re!("%s(?:は|って)(?:今)?(?:何歳|いくつ)|%sの(?:年齢|歳|年)", I, I)) || also(re!("(?:と|で|や)(?:年齢|歳|何歳)")))
            .then(|| tell(user.age.map(|a| a.to_string()), "歳だと聞きました。", "まだ年齢を聞いていません。")),
        (has(re!("%s(?:は|って|が)?(?:今)?(?:どこに|どこで)(?:住|暮)|%sの住んで", I, I))
            || also(re!("どこに?(?:住|暮)|(?:と|や)住(?:んで|所|まい)")))
        .then(|| tell(user.city.clone(), "にお住まいだと聞きました。", "どこにお住まいかは、まだ聞いていません。")),
        (has(re!("%sの(?:出身|故郷)|%s(?:は|って)どこ(?:の)?出身", I, I)) || also(re!("(?:と|や)(?:出身|故郷)")))
            .then(|| tell(user.home.clone(), "のご出身だと聞きました。", "ご出身は、まだ聞いていません。")),
        (has(re!("%sの(?:仕事|職業)", I)) || also(re!("(?:と|や|で)(?:仕事|職業)")))
            .then(|| tell(user.job.clone(), "だと聞きました。", "お仕事は、まだ聞いていません。")),
        (has(re!("%sの誕生日", I)) || also(re!("(?:と|や)誕生日")))
            .then(|| tell(user.birthday.clone(), "ですね。", "お誕生日は、まだ聞いていません。")),
    ];
    let asked: Vec<String> = asked.into_iter().flatten().collect();
    if !asked.is_empty() {
        return Some(asked.concat());
    }
    if let Some(m) = re!("%s(?:は|って)(.{1,12}?)[がは](?:大)?(?:好き|嫌い|苦手)(?:ですか|だっけ|かな|か)?$", I)
        .search(&turn.t)
        .filter(|m| turn.question && !re!("^(?:何|なに|誰|だれ|どんな)").is_match(m.str(1)))
    {
        let is_in = |list: &[String]| list.iter().any(|t| t == m.str(1));
        let known = if is_in(&user.likes) {
            "お好きだと"
        } else if is_in(&user.dislikes) {
            "苦手だと"
        } else {
            "まだ"
        };
        return Some(format!("{}は、{known}聞いて{}。", m.str(1), if known == "まだ" { "いません" } else { "います" }));
    }
    if has(re!("%sの(?:嫌い|苦手)な|%s(?:は|が|って)(?:何|なに)が(?:嫌い|苦手)", I, I)) {
        return Some(tell(list(&user.dislikes), "が苦手だと聞きました。", "苦手なものは、まだ聞いていません。"));
    }
    if has(re!("%sの(?:好き|好物)|%s(?:は|が|って)(?:何|なに)が好き", I, I)) {
        return Some(tell(list(&user.likes), "が好きだと聞きました。", "好きなものは、まだ聞いていません。何がお好きですか？"));
    }
    if has(re!("%s(?:は|が|って|の).{0,4}アレルギー", I)) {
        return Some(tell(list(&user.allergies), "のアレルギーがあると聞きました。", "アレルギーのことは、まだ聞いていません。"));
    }
    if has(re!("%sの(?:ペット|飼って)|%s(?:は|って|が)(?:何|なに)を?飼って", I, I)) {
        return Some(tell(user.pet.clone(), "を飼っていると聞きました。", "ペットのことは、まだ聞いていません。"));
    }
    if has(re!("%sのこと(?:を|は|って)?(?:何|なに|どのくらい|どれくらい|どこまで)?.*(?:覚えて|知って)|何を?覚えて(?:る|い|くれた|ますか)|メモ(?:を|した)?(?:見せて|内容|教えて|は何)", I)) {
        return Some(everything(user));
    }
    None
}

fn everything(user: &User) -> String {
    let others: Vec<String> = user.others.iter().map(|(who, name)| format!("{who}は{name}")).collect();
    let or_empty = |fact: &Option<String>| fact.clone().unwrap_or_default();
    let facts = [
        ("お名前", or_empty(&user.name)),
        ("年齢", user.age.map_or(String::new(), |a| format!("{a}歳"))),
        ("お住まい", or_empty(&user.city)),
        ("ご出身", or_empty(&user.home)),
        ("お仕事", or_empty(&user.job)),
        ("誕生日", or_empty(&user.birthday)),
        ("ペット", or_empty(&user.pet)),
        ("好きなもの", user.likes.join("、")),
        ("苦手なもの", user.dislikes.join("、")),
        ("アレルギー", user.allergies.join("、")),
        ("家族や友達", others.join("、")),
        ("メモ", user.notes.join("；")),
    ];
    let known: Vec<String> = facts.iter().filter(|f| !f.1.is_empty()).map(|(key, value)| format!("{key}：{value}")).collect();
    if known.is_empty() {
        "まだ何も聞いていないので、何も覚えていません。".into()
    } else {
        format!("覚えているのは、こちらです。{}。", known.join("／"))
    }
}

/// What to say to the first thing learned.
fn acknowledge(turn: &Turn, fact: &Fact) -> String {
    let user = &turn.memory.user;
    match fact {
        Fact::Name => {
            let name = user.name.as_deref().unwrap_or_default();
            if turn.learned.len() > 1 {
                return format!("{name}さん、はじめまして！教えてくれたことは全部覚えました。");
            }
            let options =
                ["%sさん、はじめまして！今日は何を話しましょうか？", "%sさんですね、覚えました。よろしくお願いします。"];
            pick(&options, turn.memory).replace("%s", name)
        }
        Fact::Surname(name) => format!("{name}さんですね、覚えました。"),
        Fact::Age(age) => format!("{age}歳ですね、覚えました。"),
        Fact::City(city) => format!("{city}にお住まいなんですね、覚えました。暮らし心地はどうですか？"),
        Fact::Home(home) => format!("{home}のご出身なんですね、覚えました。"),
        Fact::Job(job) => format!("{job}なんですね、覚えました。お忙しいですか？"),
        Fact::Birthday(day) => format!("{day}ですね、覚えました。"),
        Fact::Other(who, name) => format!("{who}の名前は{name}ですね、覚えました。"),
        Fact::Pet(pet) => format!("{pet}を飼っているんですね。名前は何ですか？「{pet}の名前は〇〇」と教えてもらえれば覚えます。"),
        Fact::Like(thing) => {
            let options =
                ["%sが好きなんですね、覚えました。いつごろから好きなんですか？", "%s、いいですね！どんなところが好きですか？"];
            pick(&options, turn.memory).replace("%s", thing)
        }
        Fact::Dislike(thing) => format!("{thing}は苦手なんですね、覚えておきます。"),
        Fact::Allergy(thing) => {
            format!("{thing}のアレルギーですね、覚えました。食べ物や薬を選ぶときは、必ず表示を確かめてくださいね。")
        }
        Fact::Note(note) => format!("「{note}」ですね、覚えました。この会話の間は忘れません。"),
    }
}

pub fn respond(turn: &mut Turn) -> Replies {
    if let Some(reply) = recall(turn) {
        if reply == FORGOTTEN {
            turn.memory.user = User::default();
        }
        return Reply::new(520, reply).only();
    }
    let Some(fact) = turn.learned.first() else {
        return Ok(vec![]);
    };
    let mut reply = acknowledge(turn, fact);
    if re!("(?:あなた|君|そちら)(?:は|の名前)").is_match(&turn.t) {
        reply += "私はRustBotです。ルールだけで会話するプログラムです。";
    }
    // 「…が好き」 gives way to a more particular answer; a name does not.
    let small_talk = matches!(fact, Fact::Like(_) | Fact::Dislike(_) | Fact::Pet(_));
    Reply::new(if small_talk { 330 } else { 510 }, reply).only()
}
