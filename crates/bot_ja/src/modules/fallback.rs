//! What is said when no rule knows better: honest about not knowing, and never a made-up answer.

use crate::runtime::{pick, Replies, Reply, Turn};

const QUESTIONS: [&str; 5] = [
    "すみません、それは分かりません。計算、日付、単位、国や都道府県、ことわざなら答えられます。",
    "その質問には自信をもって答えられません。別の言い方で聞いてもらえますか？",
    "うーん、それは私の知らないことです。適当なことは言わないでおきます。",
    "それは私のルールにはまだ入っていません。「何ができる？」と聞いてもらえれば、できることを話します。",
    "ごめんなさい、それは答えられません。もう少し短く聞いてもらえると、分かるかもしれません。",
];
const LINES: [&str; 6] = [
    "なるほど。もう少し聞かせてください。",
    "そうなんですね。それで、どうなったんですか？",
    "うんうん、聞いていますよ。",
    "そうでしたか。どんな気持ちでしたか？",
    "へえ、そうなんですね。詳しく教えてください。",
    "そうなんですね。いつごろの話ですか？",
];
const NOT_JAPANESE: [&str; 2] =
    ["私は日本語でお話しします。日本語で書いてもらえますか？", "すみません、日本語しか分かりません。日本語でお願いします。"];

pub fn respond(turn: &mut Turn) -> Replies {
    let options: &[&str] = if turn.t.is_empty() {
        &["はい、何でしょう？", "何でも話してくださいね。"]
    } else if !turn.question && !re!(r"[^\d.+%#-]").is_match(&turn.t) {
        &["その数字で何かしましょうか？「3たす5は」のように聞いてください。"]
    } else if !re!(r"[\u3040-\u30ff\u4e00-\u9fff]").is_match(&turn.t) {
        &NOT_JAPANESE
    } else if turn.question {
        &QUESTIONS
    } else {
        &LINES
    };
    Reply::new(1, pick(options, turn.memory)).only()
}
