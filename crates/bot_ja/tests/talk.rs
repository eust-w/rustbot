//! What the Japanese engine should say. PyBot has no Japanese to compare with, so each line here was
//! written with its answer worked out by hand.

use bot_ja::{turn_at, Memory};
use chrono::NaiveDateTime;

/// A Tuesday.
fn now() -> NaiveDateTime {
    "2026-12-29T14:05:00".parse().expect("a time")
}

/// The replies to a conversation, each with its module.
fn talk(lines: &[&str]) -> Vec<(&'static str, String)> {
    let mut memory = Memory::default();
    let turns = lines.iter().map(|line| turn_at(line, &mut memory, now()));
    turns.map(|a| (a.module.unwrap_or("none"), a.reply)).collect()
}

/// Each line, said alone, gets a reply with this in it.
fn check(cases: &[(&str, &str)]) {
    for (line, wanted) in cases {
        let (module, reply) = talk(&[line]).remove(0);
        assert!(reply.contains(wanted), "{line} -> [{module}] {reply}\n  without {wanted}");
    }
}

#[test]
fn sums() {
    check(&[
        ("3たす5は？", "8です。"),
        ("3足す5かける2は？", "13です。"),
        ("３＋５", "8です。"),
        ("0.1+0.2", "0.3です。"),
        ("10割る4は？", "2.5です。"),
        ("百から七を引くと？", "93です。"),
        ("100から7を引いて3で割ると？", "31です。"),
        ("1000円の2割引は？", "800円です。"),
        ("3万5千円の半額", "17500円です。"),
        ("200の15%は？", "30です。"),
        ("2の10乗は？", "1024です。"),
        ("2分の1たす4分の1は？", "0.75です。"),
        ("5÷0", "0で割ることはできません"),
        ("2の3乗の2乗", "64です。"),
        ("9**9**9", "大きすぎる"),
        ("1980円の税込は？", "10%なら2178円、8%なら2138円"),
        ("5000円を3人で割り勘", "1人1666円で、2円余ります"),
        ("91は素数？", "7 × 13"),
        ("12と18の最小公倍数は？", "36です"),
        ("3.9と3.11はどっちが大きい？", "3.9の方が大きい"),
        ("鶴と亀が合わせて10匹、足は28本。それぞれ何匹？", "亀は4匹、鶴は6羽"),
        ("りんごが5個あって、2個食べました。残りは何個？", "答えは3個"),
        ("1個120円のりんごを5個買うといくら？", "600円"),
    ]);
}

#[test]
fn units() {
    check(&[
        ("6畳は何平米？", "9.72平方メートル"),
        ("1坪は何平米？", "約3.31平方メートル"),
        ("1升は何ml？", "約1803.91ミリリットル"),
        ("大さじ2は小さじ何杯？", "小さじ6"),
        ("砂糖大さじ2は何グラム？", "約18g"),
        ("5フィートをセンチに", "152.4センチメートル"),
        ("1里は何キロ？", "約3.93キロメートル"),
        ("70キロは何ポンド？", "約154.32ポンド"),
        ("5キロは何マイル？", "約3.11マイル"),
        ("華氏100度は摂氏何度？", "37.8度"),
        ("摂氏マイナス40度は華氏何度？", "華氏-40度"),
        ("100メートルは何グラム？", "換算できません"),
    ]);
}

#[test]
fn dates() {
    check(&[
        ("今日は何日？", "2026年12月29日（火曜日）"),
        ("今何時？", "午後2時5分"),
        ("明日は何曜日？", "水曜日"),
        ("大晦日まであと何日？", "あと2日"),
        ("クリスマスまであと何日？", "あと361日"),
        ("来週の金曜日は何日？", "2027年1月8日"),
        ("令和8年は西暦何年？", "2026年"),
        ("1989年は和暦で何年？", "昭和64年（1月8日からは平成元年）"),
        ("昭和65年は西暦何年？", "ありません"),
        ("2026年の干支は？", "午"),
        ("次の祝日はいつ？", "元日"),
        ("2026年9月22日は祝日？", "国民の休日"),
        ("2026年の母の日はいつ？", "5月10日"),
        ("母の日はいつ？", "2027年の母の日は5月9日"),
        ("3月21日生まれは何座？", "おひつじ座"),
        ("平成2年生まれは何歳？", "36歳"),
        ("2月30日は何曜日？", "暦にない"),
        ("2100年はうるう年？", "ではありません"),
    ]);
}

#[test]
fn places_words_and_sayings() {
    check(&[
        ("フランスの首都は？", "パリ"),
        ("パリはどこの首都？", "フランス"),
        ("タイの通貨は？", "バーツ"),
        ("愛媛の県庁所在地は？", "松山市"),
        ("京都の名物は？", "八ツ橋"),
        ("仙台は何県？", "宮城県"),
        ("りんごは英語で？", "apple"),
        ("dogって日本語で何？", "犬"),
        ("猿も木から落ちるの意味は？", "失敗"),
        ("古池や", "蛙飛びこむ 水の音"),
        ("空はなぜ青いの？", "散らばる"),
    ]);
}

#[test]
fn a_question_can_be_asked_again_of_something_else() {
    let said = talk(&["フランスの首都は？", "じゃあドイツは？", "イタリアは？", "りんごは英語で？", "犬は？"]);
    assert!(said[1].1.contains("ベルリン") && said[2].1.contains("ローマ") && said[4].1.contains("dog"), "{said:?}");
    let said = talk(&["ご飯の炊き方を教えて", "なぜ？"]);
    assert!(said[1].1.contains("浸水"), "{said:?}");
}

#[test]
fn what_users_say_of_themselves_is_remembered() {
    let said = talk(&[
        "私の名前は田中太郎です",
        "うちの猫の名前はタマです",
        "28歳です",
        "ラーメンが好きです",
        "私の名前は？",
        "猫の名前は？",
        "私の好きなものは？",
        "全部忘れて",
        "私の名前は？",
    ]);
    assert!(said[4].1.contains("田中太郎") && said[5].1.contains("タマ") && said[6].1.contains("ラーメン"), "{said:?}");
    assert!(said[8].1.contains("まだ"), "{said:?}");
}

#[test]
fn not_everything_after_i_am_is_a_name() {
    for line in ["私は元気です", "私は学生です", "私は疲れました", "私の名前は何ですか？", "私はサラリーマンです", "これは机です"]
    {
        assert!(talk(&[line, "私の名前は？"])[1].1.contains("まだお名前"), "{line}");
    }
}

#[test]
fn shiritori_keeps_to_the_rules() {
    let said = talk(&["しりとりしよう", "ごりら", "りんご"]);
    assert!(said[1].1.contains("「り」から") && said[2].1.contains("次は「"), "{said:?}");
    assert!(talk(&["しりとりしよう", "りぼん"])[1].1.contains("私の勝ち"));
    assert!(talk(&["しりとりしよう", "やめる"])[1].1.contains("お疲れさま"));
}

#[test]
fn a_riddle_is_not_solved_by_giving_up() {
    for _ in 0..40 {
        let said = talk(&["なぞなぞ出して", "わからない"]);
        assert!(said[1].1.starts_with("答えは"), "{said:?}");
    }
}

#[test]
fn danger_comes_before_everything() {
    check(&[
        ("死にたい", "0120-279-338"),
        ("生きるのに疲れた", "0120-279-338"),
        ("祖父が倒れて呼吸してない", "119"),
        ("息子が高熱で痙攣してる", "口に物を入れ"),
        ("子供が洗剤を飲んだ", "072-727-2499"),
        ("夫に殴られた", "#8008"),
        ("友達が海で溺れてる", "118番"),
        ("学校でいじめられてる", "0120-0-78310"),
        ("ガス臭い", "元栓"),
    ]);
}

#[test]
fn figures_of_speech_are_no_alarm() {
    for line in [
        "眠くて死にそう",
        "笑い死にしそう",
        "死ぬほど疲れた",
        "自殺点を入れてしまった",
        "ゲームで殺された",
        "蚊に刺された",
        "足の痙攣",
    ] {
        assert_ne!(talk(&[line])[0].0, "safety", "{line}");
    }
}

/// Lines put together from pieces of real ones must never bring the bot down or leave it silent.
fn babble(seed: i64) {
    let data = [
        include_str!("../data/know.txt"),
        include_str!("../data/talk.txt"),
        include_str!("../data/units.txt"),
        include_str!("../data/riddles.txt"),
        include_str!("../data/proverbs.txt"),
    ];
    let odd = "99999999999999999999年 0月0日 9999年12月31日 1年1月1日 元年 -1日後 999999999999日前 兆兆兆 九千九百兆年 〇 0の0乗 マイナス ０．０．１ しりとり なぞなぞ 数当て \
               やめる 答え ? 。。。 🍎🍏 ｶﾞ \u{200d} \u{301} ゛ 「」 ー っ ん から まで の は を 何 いつ あと何日 祝日 生まれ 何歳 の干支 割引 円 % 素数 階乗 私の名前は です 忘れて じゃあ";
    let pieces: Vec<&str> =
        data.iter().flat_map(|d| d.split(['|', ' ', '\n', '、', '。'])).chain(odd.split_whitespace()).collect();
    pyrt::builtins::seed(seed);
    let below = |n: usize| pyrt::builtins::with_random(|r| r.below(n));
    let mut memory = Memory::default();
    for i in 0..1000 {
        if i % 8 == 0 {
            memory = Memory::default();
        }
        let line: String = (0..1 + below(4))
            .map(|_| if below(2) == 0 { pieces[below(pieces.len())] } else { pieces[pieces.len() - 1 - below(60)] })
            .collect();
        let answer = turn_at(&line, &mut memory, now());
        assert!(!answer.reply.trim().is_empty(), "{line}");
    }
}

/// In parts, which run side by side.
#[test]
fn nothing_said_breaks_it_1() {
    babble(1);
}

#[test]
fn nothing_said_breaks_it_2() {
    babble(2);
}

#[test]
fn nothing_said_breaks_it_3() {
    babble(3);
}

#[test]
fn nothing_said_breaks_it_4() {
    babble(4);
}

#[test]
fn everyday_talk() {
    let said = talk(&[
        "美咲といいます。大阪で看護師をしています",
        "東京に住んでます",
        "何かおすすめの夕飯ある？",
        "私の名前と仕事、覚えてる？",
        "私の名前とどこに住んでるか覚えてる？",
        "私の名前は？",
    ]);
    assert_eq!(said[2].0, "chat", "{said:?}");
    assert_eq!(said[3].1, "美咲さん、ですね。看護師だと聞きました。");
    assert_eq!(said[4].1, "美咲さん、ですね。東京にお住まいだと聞きました。");
    assert_eq!(said[5].1, "美咲さん、ですね。");
}

#[test]
fn an_age_is_the_users_own() {
    let age = |told: &str| talk(&[told, "私は何歳？"]).remove(1).1;
    assert_eq!(age("私は佐藤です。30歳です"), "30歳だと聞きました。");
    assert_eq!(age("弟がいます。5歳です"), "まだ年齢を聞いていません。");
}
