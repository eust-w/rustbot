//! Reading a line: width, politeness, and whether it asks something.

pub use rules::text::data_lines;
use rules::text::one_width;

/// Japanese characters, as a piece of a character class.
const JAPANESE: &str = r"\u3040-\u30ff\u3400-\u4dbf\u4e00-\u9fff々〇";

/// One form for full and half width and for case. Spaces beside Japanese go, and so do the commas in
/// 1,000; other punctuation stays.
pub fn normalize(text: &str) -> String {
    let text = one_width(text).to_lowercase().replace(['〜', '～'], "~").replace('−', "-");
    let text = re!(r"\s+").replace(&text, |_| " ".into());
    let text = re!("(?<=[%s,、。?!:]) | (?=[%s,、。?!:])", JAPANESE, JAPANESE).remove(text.trim());
    re!(r"(?<=\d),(?=\d{3}(?!\d))").remove(&text)
}

/// The words alone, without punctuation and spaces.
pub fn bare(text: &str) -> String {
    re!(r"[^\w+%.#-]|_").remove(text)
}

/// Also without the polite opening and ending, to match whole sentences.
pub fn core(text: &str) -> String {
    let bare = bare(text);
    let opened = re!("^(?:あのう?|えっ?と|えーと|ええと|うーんと?|ねえねえ|ねえ|ねぇ|ねー|すみません|すいません|ちょっと|\
         ところで|ちなみに|そういえば|それじゃあ?|じゃあ?|では|もしもし|質問です|質問|rustbot|pybot)+(?=.{2})")
    .remove(&bare);
    let closed = re!(
        "(?<=.)(?:(?:について|のこと|のやり方|の方法)?を?(?:教えて|おしえて|説明して|知りたい)(?:ください|下さい|くれる|くれますか|くれませんか|\
         もらえますか|ほしい|ほしいです|欲しい|ちょうだい|よ|ね|な|です|んですが|んだけど)*|って(?:何|なに|なん)(?:ですか|なの|だっけ|でしょうか)?|\
         とは(?:何|なに|なん)?(?:ですか|でしょうか)?|でしょうか|ですかね?|なんですか|ですよね|かなあ?|かしら|だっけ|っけ|よね|(?<=[ぁ-ん])[よねなわぞ]|w+|笑)$"
    )
    .remove(&opened);
    if closed.is_empty() {
        bare
    } else {
        closed
    }
}

pub fn is_question(text: &str) -> bool {
    re!("[?]|か[。]?$|かな|の$|何|なに|なん|いつ|どこ|だれ|誰|どう|なぜ|どの|どれ|どっち|どちら|いくつ|いくら|教えて|とは$|って$")
        .is_match(text)
}

/// Katakana as hiragana.
pub fn hiragana(text: &str) -> String {
    let shift = |c: char| match c {
        'ァ'..='ヶ' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
        c => c,
    };
    text.chars().map(shift).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn width_case_and_thousands_are_evened_out() {
        assert_eq!(normalize("ﾃｽﾄ　１，０００ 円 ？"), "テスト1000円?");
        assert_eq!(normalize("1,2,3"), "1,2,3");
    }

    #[test]
    fn politeness_goes_but_a_line_is_never_emptied() {
        for (line, left) in [
            ("すみません、富士山について教えてください", "富士山"),
            ("一期一会って何ですか？", "一期一会"),
            ("教えて", "教えて"),
            ("疲れたよ", "疲れた"),
        ] {
            assert_eq!(core(&normalize(line)), left, "{line}");
        }
    }
}
