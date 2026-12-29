//! What the program itself says in each language: the opening, the help and the prompt.

use crate::language::{Lang, LANGUAGES};

/// The words around the chat.
pub struct Screen {
    pub tagline: &'static str,
    pub hint: &'static str,
    pub help: &'static str,
    pub new: &'static str,
    pub user: &'static str,
}

#[cfg(feature = "en")]
const ENGLISH: Screen = Screen {
    tagline: "A chatbot written in plain Rust. No weights, no training, just rules.",
    hint: "Type a message and press Enter. /reset starts a new conversation, /exit quits.",
    help: "Commands:
  /reset   clear the screen and start again (RustBot forgets what was said)
  /help    show this help
  /exit    quit (Ctrl+D works too)",
    new: "New conversation.",
    user: "user: ",
};
#[cfg(feature = "zh")]
const CHINESE: Screen = Screen {
    tagline: "纯 Rust 写的聊天机器人。没有权重，没有训练，只有规则。",
    hint: "输入一句话按回车。/重置 重新开始，/退出 离开。",
    help: "命令：
  /重置   清屏并重新开始（RustBot 会忘掉说过的话），也可以输入 /reset
  /帮助   显示这段帮助，也可以输入 /help
  /退出   退出，也可以输入 /exit 或按 Ctrl+D
不知道聊什么就输入「你会什么」。",
    new: "新的对话开始了。",
    user: "你: ",
};

#[cfg(feature = "ja")]
const JAPANESE: Screen = Screen {
    tagline: "Rustだけで書かれたチャットボットです。重みも学習もなく、あるのはルールだけです。",
    hint: "メッセージを入力してEnterを押してください。/リセット で最初から、/終了 で終わります。",
    help: "コマンド：
  /リセット   画面を消して最初からやり直します（話したことは忘れます）。/reset でも同じです
  /ヘルプ     この説明を表示します。/help でも同じです
  /終了       終わります。/exit や Ctrl+D でも同じです
何を話せばいいか迷ったら、「何ができる？」と入力してください。",
    new: "新しい会話を始めます。",
    user: "あなた: ",
};

#[cfg(feature = "ko")]
const KOREAN: Screen = Screen {
    tagline: "Rust만으로 쓴 챗봇입니다. 가중치도 학습도 없이 규칙뿐입니다.",
    hint: "메시지를 입력하고 Enter를 누르세요. /초기화 로 새로 시작하고, /종료 로 끝냅니다.",
    help: "명령어:
  /초기화   화면을 지우고 새로 시작합니다(나눈 이야기는 잊습니다). /reset 도 같습니다
  /도움말   이 설명을 보여 줍니다. /help 도 같습니다
  /종료     끝냅니다. /exit 나 Ctrl+D 도 같습니다
무슨 말을 할지 모르겠으면 \"뭐 할 수 있어?\"라고 입력해 보세요.",
    new: "새 대화를 시작합니다.",
    user: "나: ",
};

#[cfg(feature = "es")]
const SPANISH: Screen = Screen {
    tagline: "Un chatbot escrito solo en Rust. Sin pesos ni entrenamiento: solo reglas.",
    hint: "Escribe un mensaje y pulsa Intro. /reiniciar empieza de nuevo, /salir termina.",
    help: "Comandos:
  /reiniciar   borra la pantalla y empieza de nuevo (RustBot olvida lo dicho); también /reset
  /ayuda       muestra esta ayuda; también /help
  /salir       termina; también /exit o Ctrl+D
Si no sabes por dónde empezar, escribe «¿qué sabes hacer?».",
    new: "Conversación nueva.",
    user: "tú: ",
};

#[cfg(feature = "fr")]
const FRENCH: Screen = Screen {
    tagline: "Un chatbot écrit uniquement en Rust. Ni poids ni entraînement : seulement des règles.",
    hint: "Écris un message et appuie sur Entrée. /recommencer repart de zéro, /quitter termine.",
    help: "Commandes :
  /recommencer   efface l’écran et repart de zéro (RustBot oublie ce qui a été dit) ; /reset aussi
  /aide          affiche cette aide ; /help aussi
  /quitter       termine ; /exit ou Ctrl+D aussi
Si tu ne sais pas par où commencer, écris « que sais-tu faire ? ».",
    new: "Nouvelle conversation.",
    user: "toi: ",
};

#[cfg(feature = "de")]
const GERMAN: Screen = Screen {
    tagline: "Ein Chatbot, nur in Rust geschrieben. Keine Gewichte, kein Training, nur Regeln.",
    hint: "Schreib eine Nachricht und drücke Enter. /neu beginnt von vorn, /beenden hört auf.",
    help: "Befehle:
  /neu       löscht den Bildschirm und beginnt von vorn (RustBot vergisst das Gesagte); auch /reset
  /hilfe     zeigt diese Hilfe; auch /help
  /beenden   hört auf; auch /exit oder Strg+D
Wenn du nicht weißt, wo du anfangen sollst, schreib „Was kannst du?“.",
    new: "Neues Gespräch.",
    user: "du: ",
};

#[cfg(feature = "ru")]
const RUSSIAN: Screen = Screen {
    tagline: "Чат-бот, написанный только на Rust. Ни весов, ни обучения — одни правила.",
    hint: "Введите сообщение и нажмите Enter. /заново начинает сначала, /выход завершает.",
    help: "Команды:
  /заново   очищает экран и начинает сначала (RustBot забывает сказанное); также /reset
  /помощь   показывает эту справку; также /help
  /выход    завершает; также /exit или Ctrl+D
Если не знаете, с чего начать, напишите «что ты умеешь?».",
    new: "Новый разговор.",
    user: "вы: ",
};

#[cfg(feature = "ar")]
const ARABIC: Screen = Screen {
    tagline: "روبوت دردشة مكتوب بلغة Rust وحدها. لا أوزان ولا تدريب، قواعد فقط.",
    hint: "اكتب رسالة واضغط Enter. ‎/جديد‎ يبدأ من جديد، و‎/خروج‎ ينهي المحادثة.",
    help: "الأوامر:
  /جديد     يمسح الشاشة ويبدأ من جديد (ينسى RustBot ما قيل)، وكذلك /reset
  /مساعدة   يعرض هذه المساعدة، وكذلك /help
  /خروج     ينهي المحادثة، وكذلك /exit أو Ctrl+D
إن لم تعرف من أين تبدأ فاكتب «ماذا تستطيع أن تفعل؟».",
    new: "محادثة جديدة.",
    user: "أنت: ",
};

/// The words in the language the user has fixed, or else in the first of this build.
pub fn screen(lang: Option<Lang>) -> Screen {
    match lang.unwrap_or(LANGUAGES[0].lang) {
        #[cfg(feature = "en")]
        Lang::En => ENGLISH,
        #[cfg(feature = "zh")]
        Lang::Zh => CHINESE,
        #[cfg(feature = "ja")]
        Lang::Ja => JAPANESE,
        #[cfg(feature = "ko")]
        Lang::Ko => KOREAN,
        #[cfg(feature = "es")]
        Lang::Es => SPANISH,
        #[cfg(feature = "fr")]
        Lang::Fr => FRENCH,
        #[cfg(feature = "de")]
        Lang::De => GERMAN,
        #[cfg(feature = "ru")]
        Lang::Ru => RUSSIAN,
        #[cfg(feature = "ar")]
        Lang::Ar => ARABIC,
        #[allow(unreachable_patterns)]
        _ => unreachable!("only the languages of this build are chosen"),
    }
}

/// What a line typed in the chat asks of the program, in any of the languages.
#[derive(Debug, PartialEq)]
pub enum Command {
    Exit,
    Help,
    Reset,
}

/// Input methods may type a command in full width.
pub fn command(text: &str) -> Option<Command> {
    match rules::text::one_width(text).trim().to_lowercase().as_str() {
        "/exit" | "/quit" | "/bye" | "/退出" | "/再见" | "/終了" | "/さようなら" | "/종료" | "/salir" | "/quitter"
        | "/beenden" | "/выход" | "/خروج" => Some(Command::Exit),
        "/help" | "/帮助" | "/ヘルプ" | "/도움말" | "/ayuda" | "/aide" | "/hilfe" | "/помощь" | "/مساعدة" => {
            Some(Command::Help)
        }
        "/reset" | "/重置" | "/重新开始" | "/リセット" | "/초기화" | "/reiniciar" | "/recommencer" | "/neu" | "/заново"
        | "/جديد" => Some(Command::Reset),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The help names three commands, and each does what it is named for.
    #[test]
    fn the_commands_in_the_help_work() {
        for l in LANGUAGES {
            let help = screen(Some(l.lang)).help;
            let named: Vec<_> = help.lines().filter_map(|l| l.strip_prefix("  /")?.split_whitespace().next()).collect();
            let done: Vec<_> = named.iter().map(|c| command(&format!("/{c}"))).collect();
            assert!([Command::Reset, Command::Help, Command::Exit].into_iter().all(|c| done.contains(&Some(c))), "{named:?}");
            assert_eq!(done.len(), 3);
        }
    }
}
