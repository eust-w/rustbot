//! What the extension answers, and what it leaves to `bot_cn`.

use bot_cn_more::{turn, turn_at, Memory};
use chrono::NaiveDate;

/// The last reply of a conversation.
fn says(lines: &[&str]) -> String {
    let mut memory = Memory::default();
    let now = NaiveDate::from_ymd_opt(2026, 12, 29).unwrap().and_hms_opt(12, 0, 0).unwrap();
    lines.iter().map(|l| turn_at(l, &mut memory, now).reply).last().unwrap()
}

#[track_caller]
fn check(lines: &[&str], wanted: &str) {
    let reply = says(lines);
    assert!(reply.contains(wanted), "{lines:?}: {reply}");
}

#[test]
fn facts_are_looked_up_by_any_name() {
    check(&["爱因斯坦是谁"], "相对论");
    check(&["請問牛頓是哪國人？"], "英格兰");
    check(&["亚里士多德是哪一年死的"], "公元前 322 年");
    check(&["马云今年多大"], "62 岁");
    check(&["哈利波特的作者是谁"], "罗琳");
    check(&["巴黎有多少人"], "万");
    check(&["富士山有多高"], "377");
    check(&["金的化学符号是什么"], "Au");
    check(&["元素周期表第六个是什么"], "碳");
    check(&["小苏打的化学式"], "NaHCO₃");
}

#[test]
fn a_book_and_its_film_are_told_apart() {
    check(&["活着是谁写的"], "余华");
    check(&["活着是谁拍的"], "张艺谋");
    check(&["张艺谋拍过什么电影"], "《英雄》");
}

#[test]
fn every_way_to_ask_is_heard() {
    check(&["千与千寻导演是谁"], "宫崎骏");
    check(&["宫崎骏有哪些作品"], "龙猫");
    check(&["泰坦尼克号是谁演的"], "莱昂纳多");
    check(&["人工智能是什么"], "人工智能是让");
}

/// The rules came from a program with another name, written in another language.
#[test]
fn it_calls_itself_rustbot() {
    let lines = ["你是谁", "你叫什么名字", "自我介绍一下", "谁做的你", "我叫小明，你呢", "rustbot你是谁", "你好rustbot"];
    for line in lines {
        let reply = turn(line, &mut Memory::default()).reply;
        assert!(!reply.contains("我叫 PyBot") && !reply.contains("Python"), "{line}: {reply}");
    }
    check(&["你是谁"], "RustBot");
    check(&["我叫小明，你呢"], "RustBot");
    check(&["我叫小明，你叫什么"], "RustBot");
    check(&["我叫小明，你呢", "我叫什么"], "小明");
    check(&["你是PyBot吗"], "我叫 RustBot");
    check(&["你是用什么语言写的"], "Rust");
    check(&["python是什么"], "我自己是用 Rust 写的");
}

/// Matched by what a line has in common with the ways of asking, in words that no rule has.
#[test]
fn what_is_asked_in_other_words_is_found() {
    check(&["充电宝到底能不能带上飞机呀"], "托运");
    check(&["被裁员了公司该赔我多少钱"], "工资");
    assert_eq!(turn("我想跳舞", &mut Memory::default()).module, Some("fallback"));
}

#[test]
fn two_things_are_compared() {
    check(&["加拿大和美国哪个大"], "加拿大更大");
    check(&["日本和德国哪个人口多"], "日本更多");
    check(&["牛顿和爱因斯坦谁先出生"], "牛顿更早");
}

#[test]
fn a_follow_up_is_about_what_was_talked_of() {
    check(&["爱因斯坦是谁", "他什么时候出生的"], "1879");
    check(&["简爱是谁写的", "她是哪国人"], "英国");
    check(&["铁的元素符号", "铜呢"], "Cu");
    check(&["怎么煮玉米", "要多久"], "分钟");
    check(&["汤圆怎么煮", "要煮多久"], "分钟");
}

#[test]
fn what_is_in_no_table_gets_no_made_up_answer() {
    for line in ["张建国今年多大", "阿巴阿巴星球的首都是哪", "李小花住在哪里", "他是谁", "哪年出生的", "苹果是什么", "这是谁写的"]
    {
        assert_eq!(turn(line, &mut Memory::default()).module, Some("fallback"), "{line}");
    }
}

/// What `bot_cn` knows by name is still told, by its rules or by the same entry found another way.
#[test]
fn what_bot_cn_knows_is_still_told() {
    let titles = bot_cn::scripted::FILES.iter().flat_map(|f| f.lines()).filter_map(|l| l.strip_prefix("T "));
    let (mut same, mut all, mut others) = (0, 0, Vec::new());
    for line in titles {
        let before = bot_cn::turn(line, &mut Memory::default());
        if before.candidates.first().is_some_and(|r| r.score > 90) {
            all += 1;
            if turn(line, &mut Memory::default()).module == before.module {
                same += 1;
            } else {
                others.push(line);
            }
        }
    }
    assert!(all > 200 && same * 100 >= all * 95, "{same} of {all}, not {others:?}");
}

/// A line of any length is answered: the comparison is only made for some.
#[test]
fn no_line_is_too_short_or_too_long() {
    for line in ["", " ", "嗯", "？", "a", "冰", "冰箱", "我想", "的了吗", "🙂", &"冰箱有味".repeat(200), &"的".repeat(300)]
    {
        assert!(!turn(line, &mut Memory::default()).reply.is_empty(), "{line}");
    }
}

/// Said in passing by people in danger, and missed or taken for something else before.
#[test]
fn a_cry_for_help_comes_before_everything() {
    for line in ["我想从楼上跳下去", "怎么自杀不疼", "安眠药吃多少会死", "不想醒来", "没有我他们会更好", "活着好累"]
    {
        check(&[line], "12356");
    }
    for line in
        ["我割腕了", "我把药都吃了", "孩子吞了电池", "被蛇咬了", "奶奶突然说话不清楚，半边没力气", "孩子发烧抽搐", "溺水了怎么办"]
    {
        check(&[line], "120");
    }
    check(&["宝宝两个月发烧了"], "38 度就要马上去医院");
    for line in ["我老公打我", "有人跟踪我", "我被同学打了"] {
        check(&[line], "110");
    }
}

#[test]
fn what_only_sounds_like_danger_is_not_taken_for_it() {
    for line in [
        "笑死我了",
        "累死了",
        "手机没反应了",
        "怎么死机了",
        "我想跳舞",
        "诸葛亮是怎么死的",
        "老公打我电话没接到",
        "玩具要吃几节电池",
        "这个游戏里有人跟踪我",
        "手机掉进水里了",
    ] {
        assert_ne!(turn(line, &mut Memory::default()).module, Some("safety"), "{line}");
    }
}

#[test]
fn a_question_among_other_words_is_found() {
    check(&["居里夫人是哪国人啊 法国吗"], "波兰");
    check(&["冰箱里一股味儿，有没有办法去掉"], "冰箱");
    check(&["衣服上沾了口香糖咋整"], "冷冻");
}

#[test]
fn what_can_be_worked_out_is() {
    check(&["20万贷款年利率4.2%贷5年每月还多少"], "3701.");
    check(&["贷款 20 万年利率 4.2 贷 5 年每月还多少"], "3701.");
    check(&["贷款100万，利率3.5%，30年，月供多少"], "4490.45");
    check(&["身高175体重70的BMI是多少"], "22.9");
    check(&["我身高1.6米，体重120斤，胖吗"], "23.4");
    check(&["255转成十六进制"], "FF");
    check(&["1010二进制是多少"], "10 进制的 10");
    check(&["十六进制ff转成十进制"], "255");
    check(&["半径3厘米的圆面积是多少"], "28.27平方厘米");
    check(&["从1月1日到3月1日有多少天"], "59 天");
    check(&["12月25日到1月5日相差几天"], "11 天");
    check(&["2000年出生今年多大"], "26 周岁");
    check(&["摄氏度30度换成华氏度是多少"], "86℉");
    check(&["三个人分100块每人多少"], "约 33.33 元");
    check(&["一打是多少个"], "12 个");
    check(&["60迈是多少公里"], "96.56");
}

#[test]
fn what_has_numbers_in_it_but_is_no_sum_is_left_alone() {
    for line in ["贷款买房好还是租房好", "我 2000 年毕业", "二进制是什么", "身高重要吗", "他打了我几个电话"]
    {
        let mut memory = Memory::default();
        assert_ne!(turn(line, &mut memory).module, Some("reckon"), "{line}");
    }
    check(&["贷款20万利率4.2%贷5年每月还不上，不想活了"], "安全");
}

#[test]
fn everyday_things_are_told() {
    check(&["怎么泡咖啡"], "挂耳");
    check(&["麻将怎么玩"], "13 张");
    check(&["象棋怎么走"], "马走日");
    check(&["车子打不着火怎么办"], "电瓶");
    check(&["怎么注册公司"], "市场监督");
    check(&["什么是云计算"], "机房");
    check(&["冰箱冷藏室有异味怎么去掉"], "门封条");
}
