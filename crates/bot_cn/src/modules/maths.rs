//! Sums, percentages, discounts, comparisons, primes and small word problems.

use std::sync::LazyLock;

use num_bigint::BigInt;
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};

use crate::number::{decimal, float, int, replace_numbers, show, to_number, Number, NUM};
use crate::re::Caps;
use crate::runtime::{Replies, Reply, Turn};

const TOO_BIG: &str = "这个数太大了，我就不写出来了。";

#[derive(Debug, PartialEq)]
enum CalcError {
    /// Something the user should be told.
    Bad(&'static str),
    /// Not a sum after all.
    NotASum,
}
use CalcError::{Bad, NotASum};

/// 八折 is 0.8, and both 八五折 and 85折 are 0.85.
fn discount(word: &str) -> Number {
    let mut value = to_number(word).unwrap_or_else(Number::zero);
    while value >= int(10) {
        value /= int(10);
    }
    value / int(10)
}

/// 「三加五乘以二」 as a formula, or None when the line is not a sum.
fn rewrite(text: &str) -> Option<String> {
    let s = re!("^(?:请问|请|帮我|麻烦|你)*(?:计算一下|计算|算一下|算算|算一算|算)?(?:一下)?[,:]?").remove(text);
    let s = re!("[,。?!=]*(?:等于|是|得|结果是|一共是)?(?:几|多少|什么|啥)?(?:钱|块钱|元)?[呢啊呀?=。!]*$").remove(&s);
    let s = re!(r"(\d),(?=\d{3}(?!\d))").replace(&s, |m| m.str(1).into());
    let s = re!(r"(?<=\d)(?:元|块钱|块)").remove(&s);
    let s = re!("百分之(%s)", NUM).replace(&s, |m| format!("{}%", m.str(1)));
    let s = re!("(%s)分之(%s)", NUM, NUM).replace(&s, |m| format!("({}/{})", m.str(2), m.str(1)));
    let s = re!("打(%s)折(?:后|以后|之后)?", NUM).replace(&s, |m| format!("*({})", discount(m.str(1))));
    let s = re!("根号(%s)|(%s)(?:的平方根|开平方|开根号)", NUM, NUM).replace(&s, |m| format!("sqrt({})", m.either(1, 2)));
    let s = re!("的?平方(?!根)").replace(&s, |_| "**2".into());
    let s = re!("的?立方(?!根)").replace(&s, |_| "**3".into());
    let s = re!("的(%s)次方|的(%s)次幂", NUM, NUM).replace(&s, |m| format!("**({})", m.either(1, 2)));
    let s = s.replace('^', "**").replace('²', "**2").replace('³', "**3");
    let s = re!("(%s)%", NUM).replace(&s, |m| format!("({}/100)", m.str(1)));
    let s = re!(r"(?<=[\d)零一二两三四五六七八九十百千万亿])的(?=[(\d])").replace(&s, |_| "*".into());
    let s = re!(r"加上|加|\+").replace(&s, |_| "+".into());
    let s = re!("减去|减|−|–").replace(&s, |_| "-".into());
    let s = re!("乘以|乘上|乘|×|x|╳").replace(&s, |_| "*".into());
    let s = re!("除以|÷").replace(&s, |_| "/".into());
    let s = replace_numbers(&s, |n| format!("({n})"));
    let is_sum = re!(r"(?:sqrt|[\d.+\-*/()])+").full(&s).is_some() && re!(r"[+\-*/]|sqrt").is_match(&re!(r"^\(?-").remove(&s));
    is_sum.then_some(s)
}

/// A small recursive evaluator for + - * / ** () and sqrt.
struct Parser {
    tokens: Vec<String>,
    at: usize,
}

type Calc = Result<Number, CalcError>;

impl Parser {
    fn peek(&self) -> &str {
        self.tokens.get(self.at).map_or("", String::as_str)
    }

    fn take(&mut self, token: &str) -> bool {
        let found = self.peek() == token;
        self.at += usize::from(found);
        found
    }

    fn sum(&mut self) -> Calc {
        let mut value = self.product()?;
        loop {
            if self.take("+") {
                value += self.product()?;
            } else if self.take("-") {
                value -= self.product()?;
            } else {
                return Ok(value);
            }
        }
    }

    fn product(&mut self) -> Calc {
        let mut value = self.signed()?;
        loop {
            if self.take("*") {
                value *= self.signed()?;
            } else if self.take("/") {
                let below = self.signed()?;
                if below.is_zero() {
                    return Err(Bad("0 不能做除数，这个算式没有意义。"));
                }
                value /= below;
            } else {
                return Ok(value);
            }
        }
    }

    fn signed(&mut self) -> Calc {
        if self.take("+") {
            self.signed()
        } else if self.take("-") {
            Ok(-self.signed()?)
        } else {
            self.power()
        }
    }

    fn power(&mut self) -> Calc {
        let base = self.atom()?;
        if !self.take("**") {
            return Ok(base);
        }
        let up = self.signed()?;
        if base.is_zero() && up.is_negative() {
            return Err(Bad("0 没有负数次方。"));
        }
        if !up.is_integer() {
            if base.is_negative() {
                return Err(Bad("负数开方得不到实数。"));
            }
            return Number::from_float(float(&base).powf(float(&up))).ok_or(NotASum);
        }
        let digits = |n: &BigInt| n.magnitude().to_string().len();
        let size = digits(base.numer()).max(digits(base.denom()));
        if up.abs() * int(size as i64) > int(400) {
            return Err(Bad(TOO_BIG));
        }
        Ok(base.pow(up.to_integer().to_i32().ok_or(NotASum)?))
    }

    fn atom(&mut self) -> Calc {
        if self.take("(") {
            let value = self.sum()?;
            return if self.take(")") { Ok(value) } else { Err(NotASum) };
        }
        if self.take("sqrt") {
            let value = self.atom()?;
            if value.is_negative() {
                return Err(Bad("负数开平方得不到实数。"));
            }
            let (top, below) = (value.numer().sqrt(), value.denom().sqrt());
            if &(&top * &top) == value.numer() && &(&below * &below) == value.denom() {
                return Ok(Number::new(top, below));
            }
            return Number::from_float(float(&value).sqrt()).ok_or(NotASum);
        }
        let value = decimal(self.peek()).filter(|_| !self.peek().is_empty()).ok_or(NotASum)?;
        self.at += 1;
        Ok(value)
    }
}

fn calculate(text: &str) -> Calc {
    let tokens: Vec<String> = re!(r"\d+\.?\d*|\*\*|sqrt|[+\-*/()]").find_all(text).iter().map(|m| m.text().to_string()).collect();
    if tokens.concat() != text {
        return Err(NotASum);
    }
    let mut parser = Parser { tokens, at: 0 };
    let value = parser.sum()?;
    if parser.peek().is_empty() {
        Ok(value)
    } else {
        Err(NotASum)
    }
}

fn factors(mut n: u64) -> Vec<String> {
    let (mut out, mut d) = (Vec::new(), 2);
    while d * d <= n {
        while n.is_multiple_of(d) {
            out.push(d.to_string());
            n /= d;
        }
        d += 1;
    }
    if n > 1 {
        out.push(n.to_string());
    }
    out
}

const LESS: &str =
    "吃掉|吃了|送给|送了|送|给了|给|卖了|卖掉|卖|丢了|丢|用了|用掉|花了|花|借给|坏了|飞走|走了|拿走|扔了|少了|喝了|下车";
const MORE: &str = "又买|买了|买|捡了|捡到|得到|又来|来了|收到|妈妈给我|给我|多了|拿到|摘了|赚了|上车";

/// 「我有5个苹果，吃了2个，还剩几个」
fn story(text: &str) -> Option<String> {
    if !re!("还剩|剩下|还有|现在有|一共有|总共有|剩").is_match(text) || !re!("几|多少").is_match(text) {
        return None;
    }
    let start = re!(r"(?:有|带了?|买了)(%s)([^\d,。]{0,4})", NUM).search(text)?;
    let mut value = to_number(start.str(1))?;
    let mut steps = vec![show(&value)];
    let rest: String = text.chars().skip(start.end).collect();
    for m in re!(r"(%s|%s)[^,。\d]{0,4}?(%s)", MORE, LESS, NUM).find_all(&rest) {
        let amount = to_number(m.str(2))?;
        let more = re!("%s", MORE).full(m.str(1)).is_some();
        steps.push(format!("{} {}", if more { "+" } else { "-" }, show(&amount)));
        value = if more { value + amount } else { value - amount };
    }
    if steps.len() < 2 {
        return None;
    }
    let (steps, total) = (steps.join(" "), show(&value));
    if value.is_negative() {
        return Some(format!("按这个说法不够减：{steps} = {total}。是不是哪个数写错了？"));
    }
    let unit = start.str(2).chars().next().filter(|c| "个只本块元支颗条张人".contains(*c));
    Some(format!("{steps} = {total}，所以是 {total}{}。", unit.map_or(String::new(), String::from)))
}

/// The classic of chickens and rabbits in one cage, from how many heads and feet there are.
fn cage(text: &str) -> Option<Reply> {
    if !text.contains("鸡兔同笼") || !re!("头.*?(%s)|(%s)个?头", NUM, NUM).is_match(text) {
        return None;
    }
    let heads = re!(r"(%s)个?头|头[^\d零一二两三四五六七八九十百]*(%s)", NUM, NUM).search(text)?;
    let feet = re!(r"(%s)[只条个]?[脚腿足]|[脚腿足][^\d零一二两三四五六七八九十百]*(%s)", NUM, NUM).search(text)?;
    let whole = |m: &Caps| to_number(m.either(1, 2)).map(|n| n.to_integer());
    let (heads, feet) = (whole(&heads)?, whole(&feet)?);
    let all_chickens: BigInt = &heads * 2;
    let extra = &feet - &all_chickens;
    let rabbits: BigInt = &extra / 2;
    if extra.is_odd() || extra.is_negative() || rabbits > heads {
        return Some(Reply::new(620, format!("头 {heads}、脚 {feet} 凑不出整数只的鸡和兔，题目的数可能有误。")));
    }
    let chickens = &heads - &rabbits;
    let reply =
        format!("假设全是鸡，有 {all_chickens} 只脚，还差 {extra} 只，每换一只兔多 2 只脚：兔 {rabbits} 只，鸡 {chickens} 只。");
    Some(Reply::new(620, reply))
}

fn compare(text: &str) -> Option<Reply> {
    let m = re!("(-?%s)(?:和|跟|与|还是|,)(-?%s)(?:哪个|哪一个|谁|比)(?:更|比较)?(大|小)", NUM, NUM).search(text)?;
    let signed = |s: &str| {
        let value = to_number(s.trim_start_matches('-'))?;
        Some(if s.starts_with('-') { -value } else { value })
    };
    let (a, b) = (signed(m.str(1))?, signed(m.str(2))?);
    if a == b {
        return Some(Reply::new(620, format!("一样大，都是 {}。", show(&a))));
    }
    let (big, small) = (show((&a).max(&b)), show((&a).min(&b)));
    let wanted = if m.str(3) == "大" { &big } else { &small };
    Some(Reply::new(620, format!("{wanted} 更{}：{big} > {small}。", m.str(3))))
}

/// Primes, odd and even numbers, common factors and multiples, and factorials.
fn about_integers(text: &str) -> Option<Reply> {
    static TRILLION: LazyLock<BigInt> = LazyLock::new(|| BigInt::from(10u64.pow(12)));
    let reply = |text: String| Some(Reply::new(620, text));
    let whole = |s: &str| to_number(s).map(|n| n.to_integer());
    let below_trillion = |n: &BigInt| n.to_u64().filter(|_| n < &*TRILLION);
    if let Some(m) = re!("(%s)(?:是不是|是)(?:一个)?(质数|素数|偶数|奇数)", NUM).search(text) {
        let kind = m.str(2);
        if let Some(n) = to_number(m.str(1)).filter(Number::is_integer).and_then(|n| below_trillion(&n.to_integer())) {
            if ["偶数", "奇数"].contains(&kind) {
                return reply(format!("{n} 是{}。", if n % 2 == 0 { "偶数" } else { "奇数" }));
            }
            return reply(match factors(n)[..] {
                [] => format!("不是，{n} 按定义不算{kind}。"),
                [_] => format!("是，{n} 是{kind}，只能被 1 和它自己整除。"),
                ref parts => format!("不是，{n} = {}。", parts.join(" × ")),
            });
        }
    }
    if let Some(m) = re!("(%s)(?:和|跟|与|,)(%s)的?最(大公约数|大公因数|小公倍数)", NUM, NUM).search(text) {
        let (a, b) = (whole(m.str(1))?, whole(m.str(2))?);
        if !a.is_zero() && !b.is_zero() {
            let result = if m.str(3).contains('倍') { a.lcm(&b) } else { a.gcd(&b) };
            return reply(format!("{a} 和 {b} 的最{}是 {result}。", m.str(3)));
        }
    }
    if let Some(m) = re!("(%s)分解质因数|分解质因数:?(%s)", NUM, NUM).search(text) {
        if let Some(n) = below_trillion(&whole(m.either(1, 2))?).filter(|n| *n > 1) {
            return reply(format!("{n} = {}。", factors(n).join(" × ")));
        }
    }
    let m = re!("(%s)的阶乘|(%s)!$", NUM, NUM).search(text).filter(|m| m.get(1).is_some() || m.text() == text)?;
    let value = to_number(m.either(1, 2))?;
    if !value.is_integer() {
        return reply("只有自然数才有阶乘。".into());
    }
    if value > int(30) {
        return reply(TOO_BIG.into());
    }
    let n = value.to_integer().to_u32()?;
    let product = (1..=n).fold(BigInt::one(), |product, i| product * i);
    reply(format!("{n}! = {product}。"))
}

/// 「买3个苹果每个5元一共多少钱」
fn price(text: &str) -> Option<Reply> {
    const EACH: &str = "[个只本斤件张瓶盒支袋杯条块份]";
    let m = re!(r"(%s)%s[^\d,。]{0,6}?,?(?:每|一)%s(%s)(?:元|块)钱?.*(?:多少|几块)", NUM, EACH, EACH, NUM).search(text)?;
    let (count, price) = (to_number(m.str(1))?, to_number(m.str(2))?);
    let total = show(&(&count * &price));
    Some(Reply::new(610, format!("{} × {} = {total}，一共 {total} 元。", show(&count), show(&price))))
}

pub fn respond(turn: &mut Turn) -> Replies {
    let text = turn.n.replace(' ', "");
    let found = cage(&text).or_else(|| compare(&text)).or_else(|| about_integers(&text)).or_else(|| price(&text));
    if let Some(reply) = found {
        return reply.only();
    }
    // Dates and telephone numbers are not sums.
    if re!(r"\d{4}-\d{1,2}(-\d{1,2})?|[\d-]{11,}|\d{4}/\d{1,2}/\d{1,2}").full(&text).is_some() {
        return Ok(vec![]);
    }
    if let Some(formula) = rewrite(&text) {
        let value = match calculate(&formula) {
            Ok(value) => value,
            Err(Bad(why)) => return Reply::new(600, why).only(),
            Err(NotASum) => return Ok(vec![]),
        };
        if value.abs() > Number::from(BigInt::from(10).pow(60)) {
            return Reply::new(600, TOO_BIG).only();
        }
        let shown = show(&value);
        let reply = if shown.starts_with('约') { format!("{shown}。") } else { format!("等于 {shown}。") };
        return Reply::new(600, reply).last_number(value.to_string()).only();
    }
    Ok(story(&text).map(|s| Reply::new(590, s)).into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::number::ratio;

    #[test]
    fn sums_that_would_never_end_are_refused() {
        for formula in ["9**9**9", "10**100000", "(2**300)**300"] {
            assert_eq!(calculate(formula), Err(Bad(TOO_BIG)));
        }
    }

    #[test]
    fn sums_are_exact() {
        for (formula, value) in [
            ("0.1+0.2", ratio(3, 10)),
            ("(1+2)*3", int(9)),
            ("2**-2", ratio(1, 4)),
            ("sqrt(9/4)", ratio(3, 2)),
            ("-2**2", int(-4)),
        ] {
            assert_eq!(calculate(formula), Ok(value));
        }
        assert_eq!(calculate("(1+2"), Err(NotASum));
    }
}
