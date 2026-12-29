//! One reply per line of input, with the module it came from: `say LANG < lines`.
//! A line `NOW=2026-12-29T10:30:00` sets the clock, and `RESET` starts again.

use std::io::BufRead;

use bot_intl::Memory;

fn main() {
    let lang = std::env::args().nth(1).unwrap_or_default();
    let turn_at = match lang.as_str() {
        #[cfg(feature = "ko")]
        "ko" => bot_intl::korean::turn_at,
        #[cfg(feature = "es")]
        "es" => bot_intl::spanish::turn_at,
        #[cfg(feature = "fr")]
        "fr" => bot_intl::french::turn_at,
        #[cfg(feature = "de")]
        "de" => bot_intl::german::turn_at,
        #[cfg(feature = "ru")]
        "ru" => bot_intl::russian::turn_at,
        #[cfg(feature = "ar")]
        "ar" => bot_intl::arabic::turn_at,
        _ => panic!("say LANG"),
    };
    let mut now = "2026-12-29T10:30:00".parse().expect("a time");
    let mut memory = Memory::default();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        if let Some(time) = line.strip_prefix("NOW=") {
            now = time.parse().expect("a time");
        } else if line == "RESET" {
            memory = Memory::default();
        } else {
            let answer = turn_at(&line, &mut memory, now);
            println!("{line}\n    [{}] {}", answer.module.unwrap_or("none"), answer.reply);
        }
    }
}
