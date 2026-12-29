//! Sums, percentages, discounts, tax, splitting a bill, comparisons, primes and small word problems.

use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};
use rules::sums::{calculate, factors, CalcError::*, Refused};

use crate::number::{int, ratio, replace_numbers, show, to_number, Number, NUM};
use crate::runtime::{Replies, Reply, Turn};

/// What the user is told of a sum that has no answer.
fn refusal(why: Refused) -> &'static str {
    match why {
        Refused::DividedByZero => "0で割ることはできません。",
        Refused::ZeroToNegative => "0の負の数乗は計算できません。",
        Refused::PowerOfNegative => "負の数のその累乗は、実数になりません。",
        Refused::RootOfNegative => "負の数の平方根は、実数にはなりません。",
        Refused::TooBig => "大きすぎる数なので、書き出すのはやめておきます。",
    }
}

/// 「100から7を引いて3で割ると」: each step is done to all that came before it.
fn steps(text: &str) -> Option<String> {
    let m = re!("^(.+(?:足し|たし|加え|引い|ひい|掛け|かけ|割っ|わっ)て)、?(?:から)?、?(?:それ(?:に|を|から))?(%s)(?:を|で)(足|た|加|引|ひ|掛|か|割|わ)(?:す|し|え|く|い|け|る|っ).*", NUM).full(text)?;
    let left = steps(m.str(1)).or_else(|| rewrite(m.str(1)))?;
    let sign = match m.str(3) {
        "足" | "た" | "加" => '+',
        "引" | "ひ" => '-',
        "掛" | "か" => '*',
        _ => '/',
    };
    Some(format!("({left}){sign}({})", to_number(m.str(2))?))
}

/// 「3たす5かける2は？」 as a formula, or None when the line is not a sum.
fn rewrite(text: &str) -> Option<String> {
    let s = re!("^(?:じゃあ?|では|ねえ|次の)*(?:計算(?:して)?[:、。]?)?").remove(text);
    let s = re!("(?:[=は、]|って|の?答えは?|すると|したら|だと|なら|を|と)*(?:いくつ|いくら|何円|何|なに|なん|どうなる|計算(?:して)?|教えて|求めて|解いて)?\
         (?:になる|になります|ですか|でしょうか|でしょう|です|ください|くれる|かな|か|の|だ)*[?。!=、は]*$")
    .remove(&s);
    let s = re!("(?<=[0-9十百千万億兆])円").remove(&s);
    let s = re!("(%s)割(%s)分", NUM, NUM).replace(&s, |m| format!("({}/10+{}/100)割合", m.str(1), m.str(2)));
    let s = re!("(%s)割(?=引|の|$|オフ|off)", NUM).replace(&s, |m| format!("({}/10)割合", m.str(1)));
    let s = re!("(%s)(?:%|パーセント)", NUM).replace(&s, |m| format!("({}/100)割合", m.str(1)));
    let s = re!("の?割合(?:引き?|オフ|off)").replace(&s, |_| "割合引".into());
    let s = re!(r"の?(\([^()]*\))割合引(?:後|した値段|の値段)?").replace(&s, |m| format!("*(1-{})", m.str(1)));
    let s = re!("の?(?:半額|半分)").replace(&s, |_| "/2".into());
    let s = re!(r"の(?=\([^()]*\)割合)").replace(&s, |_| "*".into());
    let s = s.replace("割合", "");
    let s = re!("(%s)分の(%s)", NUM, NUM).replace(&s, |m| format!("({}/{})", m.str(2), m.str(1)));
    let s = re!("(?:ルート|√)(%s)|(%s)の(?:平方根|ルート)", NUM, NUM).replace(&s, |m| format!("sqrt({})", m.either(1, 2)));
    // 「2の3乗の2乗」 is (2の3乗)の2乗, where 2**3**2 would be 2の9乗.
    let s = re!("の?(%s)乗の(%s)乗", NUM, NUM).replace(&s, |m| format!("**(({})*({}))", m.str(1), m.str(2)));
    let s = re!("の?(%s)乗", NUM).replace(&s, |m| format!("**({})", m.str(1)));
    let s = s.replace('^', "**").replace('²', "**2").replace('³', "**3");
    // 「6を2で割る」「3に4をかける」「10から3を引く」
    let s = re!("を(%s)で(?:割る|わる|割って|割った)", NUM).replace(&s, |m| format!("/{}", m.str(1)));
    let s = re!("に(%s)を(?:足す|たす|足して|加える|足した)", NUM).replace(&s, |m| format!("+{}", m.str(1)));
    let s = re!("に(%s)を(?:掛ける|かける|掛けて|かけて|掛けた|かけた)", NUM).replace(&s, |m| format!("*{}", m.str(1)));
    let s = re!("から(%s)を?(?:引く|ひく|引いて|引いた)", NUM).replace(&s, |m| format!("-{}", m.str(1)));
    let s = re!("の(%s)倍", NUM).replace(&s, |m| format!("*{}", m.str(1)));
    let s = re!("を?(?:足す|たす|足して|たして|プラス)").replace(&s, |_| "+".into());
    let s = re!("を?(?:引く|ひく|引いて|ひいて|マイナス)").replace(&s, |_| "-".into());
    let s = re!("を?(?:掛ける|かける|掛けて|かけて|×|x|✕)").replace(&s, |_| "*".into());
    let s = re!("を?(?:割る|わる|割って|わって|÷)").replace(&s, |_| "/".into());
    let s = replace_numbers(&s, |n| format!("({n})"));
    let is_sum = re!(r"(?:sqrt|[\d.+\-*/()])+").full(&s).is_some() && re!(r"[+\-*/]|sqrt").is_match(&re!(r"^\(?-").remove(&s));
    is_sum.then_some(s)
}

/// 「1000円の税込」「税抜1000円」
fn tax(text: &str) -> Option<Reply> {
    let m = re!("(%s)円(?:の|に|で|は|を)?(?:税込|消費税)|税(?:抜き?|別)(?:で|の)?(%s)円", NUM, NUM).search(text)?;
    let price = to_number(m.either(1, 2))?;
    let with = |rate: i64| show(&(&price * ratio(100 + rate, 100)).floor());
    let text =
        format!("{}円に消費税を足すと、税率10%なら{}円、8%なら{}円です（1円未満は切り捨て）。", show(&price), with(10), with(8));
    Some(Reply::new(620, text))
}

/// 「5000円を3人で割り勘」
fn split(text: &str) -> Option<Reply> {
    let m = re!("(%s)円(?:を|の)?(%s)人で?(?:割り勘|わりかん|割勘|割る|割ると|割ったら|分ける|分けると|分けたら)", NUM, NUM)
        .search(text)?;
    let whole = |s: &str| to_number(s).filter(Number::is_integer).map(|n| n.to_integer());
    let (price, people) = (whole(m.str(1))?, whole(m.str(2))?);
    if people.is_zero() {
        return Some(Reply::new(620, "0人では割れません。"));
    }
    let (each, left) = price.div_rem(&people);
    let left = if left.is_zero() { "ちょうど割り切れます".to_string() } else { format!("{left}円余ります") };
    Some(Reply::new(620, format!("1人{each}円で、{left}。")))
}

/// The classic of cranes and tortoises, from how many heads and feet there are.
fn cranes(text: &str) -> Option<Reply> {
    if !re!("(?:鶴|つる|ツル)と?(?:亀|かめ|カメ)").is_match(text) {
        return None;
    }
    let heads = re!("(?:頭|あたま|合わせて|合計|全部で)[がはの数]*(%s)|(%s)(?:匹|羽)", NUM, NUM).search(text)?;
    let feet = re!("(?:足|脚|あし)[がはの数合計]*(%s)", NUM).search(text)?;
    let (heads, feet) = (to_number(heads.either(1, 2))?.to_integer(), to_number(feet.str(1))?.to_integer());
    let all_cranes: BigInt = &heads * 2;
    let extra = &feet - &all_cranes;
    let tortoises: BigInt = &extra / 2;
    if extra.is_odd() || extra.is_negative() || tortoises > heads {
        return Some(Reply::new(620, format!("頭{heads}、足{feet}本では、鶴と亀の数が合いません。数を確かめてください。")));
    }
    let cranes = &heads - &tortoises;
    let reply = format!(
        "全部が鶴なら足は{all_cranes}本で、{extra}本足りません。1匹を亀に替えるごとに2本増えるので、亀は{tortoises}匹、鶴は{cranes}羽です。"
    );
    Some(Reply::new(620, reply))
}

fn compare(text: &str) -> Option<Reply> {
    let m =
        re!("(-?%s)(?:と|、|か)(-?%s)(?:と|では|で|は|の)*、?(?:どっち|どちら)(?:の方|のほう|の数)?[がは]?(大き|小さ)", NUM, NUM)
            .search(text)?;
    let signed = |s: &str| {
        let value = to_number(s.trim_start_matches('-'))?;
        Some(if s.starts_with('-') { -value } else { value })
    };
    let (a, b) = (signed(m.str(1))?, signed(m.str(2))?);
    if a == b {
        return Some(Reply::new(620, format!("どちらも{}で、同じです。", show(&a))));
    }
    let (big, small) = (show((&a).max(&b)), show((&a).min(&b)));
    let wanted = if m.str(3) == "大き" { &big } else { &small };
    Some(Reply::new(620, format!("{wanted}の方が{}いです（{big} > {small}）。", m.str(3))))
}

/// Primes, odd and even numbers, common factors and multiples, and factorials.
fn about_integers(text: &str) -> Option<Reply> {
    let reply = |text: String| Some(Reply::new(620, text));
    let whole = |s: &str| to_number(s).filter(Number::is_integer).map(|n| n.to_integer());
    let below_trillion = |n: BigInt| n.to_u64().filter(|n| *n < 10u64.pow(12));
    if let Some(m) = re!("(%s)(?:は|って)(素数|偶数|奇数)", NUM).search(text) {
        let n = below_trillion(whole(m.str(1))?)?;
        if m.str(2) != "素数" {
            return reply(format!("{n}は{}です。", if n % 2 == 0 { "偶数" } else { "奇数" }));
        }
        return reply(match factors(n)[..] {
            [] => format!("いいえ、{n}は素数に含めません。"),
            [_] => format!("はい、{n}は素数です。1と{n}でしか割り切れません。"),
            ref parts => format!("いいえ、{n} = {} なので素数ではありません。", parts.join(" × ")),
        });
    }
    if let Some(m) = re!("(%s)(?:と|、)(%s)の?最(大公約数|小公倍数)", NUM, NUM).search(text) {
        let (a, b) = (whole(m.str(1))?, whole(m.str(2))?);
        if !a.is_zero() && !b.is_zero() {
            let result = if m.str(3).contains('倍') { a.lcm(&b) } else { a.gcd(&b) };
            return reply(format!("{a}と{b}の最{}は{result}です。", m.str(3)));
        }
    }
    if let Some(m) = re!("(%s)[をの]?素因数分解", NUM).search(text) {
        let n = below_trillion(whole(m.str(1))?).filter(|n| *n > 1)?;
        return reply(format!("{n} = {} です。", factors(n).join(" × ")));
    }
    let m = re!("(%s)の?階乗|^(%s)!", NUM, NUM).search(text)?;
    let Some(n) = whole(m.either(1, 2)) else {
        return reply("階乗は0以上の整数で考えます。".into());
    };
    if n > BigInt::from(30) {
        return reply(refusal(Refused::TooBig).into());
    }
    let product = (1..=n.to_u32()?).fold(BigInt::one(), |product, i| product * i);
    reply(format!("{n}の階乗は{product}です。"))
}

const THINGS: &str = "[個本枚冊匹羽人台杯袋箱つ]";

/// 「1個120円のりんごを5個買うといくら」
fn price(text: &str) -> Option<Reply> {
    let m = re!("(?:1|一)%s(%s)円.{0,10}?(%s)%s.*(?:いくら|何円|合計)", THINGS, NUM, NUM, THINGS).search(text)?;
    let (each, count) = (to_number(m.str(1))?, to_number(m.str(2))?);
    Some(Reply::new(620, format!("{} × {} = {}円です。", show(&each), show(&count), show(&(&each * &count)))))
}

/// 「りんごが5個あって、2個食べました。残りは何個」
fn story(text: &str) -> Option<Reply> {
    if !re!("(?:残り|のこり|残って|全部で|今|合わせて).*(?:何|いくつ|いくら)").is_match(text) {
        return None;
    }
    let start = re!("(%s)(円|%s)(?:が|を)?(?:あって|あり|ある|持って|もって|いて|いま|いた)", NUM, THINGS).search(text)?;
    let mut value = to_number(start.str(1))?;
    let mut steps = vec![show(&value)];
    let rest: String = text.chars().skip(start.end).collect();
    let step = re!(
        "(%s)(?:円|%s)(?:を)?(?:友達に|友だちに|弟に|妹に|兄に|姉に|母に|父に|店で)?(食べ|たべ|あげ|使|つか|飲|売|なくし|捨て|帰|飛んで|落とし|割れ|もらっ|もらい|買|拾|増え|来|き[たて]|加わ)",
        NUM,
        THINGS
    );
    for m in step.find_all(&rest) {
        let amount = to_number(m.str(1))?;
        let more = re!("もら|買|拾|増え|来|き|加わ").is_match(m.str(2));
        steps.push(format!("{} {}", if more { "+" } else { "-" }, show(&amount)));
        value = if more { value + amount } else { value - amount };
    }
    if steps.len() < 2 {
        return None;
    }
    if value.is_negative() {
        return Some(Reply::new(610, format!("{} だと足りなくなります。数を確かめてもらえますか？", steps.join(" "))));
    }
    let unit = start.str(2);
    Some(Reply::new(610, format!("{} = {}で、答えは{}{unit}です。", steps.join(" "), show(&value), show(&value))))
}

pub fn respond(turn: &mut Turn) -> Replies {
    let text = turn.n.replace(' ', "");
    let found = tax(&text)
        .or_else(|| split(&text))
        .or_else(|| cranes(&text))
        .or_else(|| compare(&text))
        .or_else(|| about_integers(&text))
        .or_else(|| price(&text))
        .or_else(|| story(&text));
    if let Some(reply) = found {
        return reply.only();
    }
    // Dates and telephone numbers are not sums.
    if re!(r"\d{4}-\d{1,2}(-\d{1,2})?|[\d-]{10,}|\d{4}/\d{1,2}/\d{1,2}").full(&text).is_some() {
        return Ok(vec![]);
    }
    if let Some(m) = re!("(%s)割(?:は|って)何(?:%|パーセント).*", NUM).full(&text) {
        let value = to_number(m.str(1)).unwrap_or_else(Number::zero) * int(10);
        return Reply::new(600, format!("{}割は{}%です。", m.str(1), show(&value))).only();
    }
    let Some(formula) = steps(&text).or_else(|| rewrite(&text)) else {
        return Ok(vec![]);
    };
    let value = match calculate(&formula) {
        Ok(value) => value,
        Err(Bad(why)) => return Reply::new(600, refusal(why)).only(),
        Err(NotASum) => return Ok(vec![]),
    };
    if value.abs() > Number::from(BigInt::from(10).pow(60)) {
        return Reply::new(600, refusal(Refused::TooBig)).only();
    }
    let yen = if text.contains('円') && value >= int(0) { "円" } else { "" };
    Reply::new(600, format!("{}{yen}です。", show(&value))).last_number(value.to_string()).only()
}
