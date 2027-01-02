# Changelog

## Unreleased

- **Online, if you allow it**: with `--online`, questions that the rules cannot answer are looked up on Wikipedia and the web, and answered with a quote and its link. It also tells the weather, searches, reads pages, and finds code on Stack Overflow, GitHub, crates.io and npm. Without the option it uses no network, as before. [What is sent where](docs/online.md).
- **Web pages and programs**: with `--act` it works a browser with an empty profile, and your programs, one step for each line you say. It needs [cua-driver](https://github.com/trycua/cua), asks before pressing a button that may send or change something, and types no passwords.
- **Sums in Chinese**: loans, BMI, other number bases, circles, ages and days between dates are worked out instead of explained.
- **Chinese answers more everyday talk**: 2,661 things people ask about, with some 50,000 ways of asking. They were written with language models while the program was made, each answer checked by a second model; the program itself still has no model. Another 46 entries, on games, paperwork, cars and small skills, were written by a model too and not checked by a second. No person has reviewed them all.
- **Fewer answers beside the point**: a rule that only happens to find its word in a long line is no longer believed. Of 461 free lines kept apart, 29.3% are answered well (0.2.0: 16.3%) and 17.4% wrongly (0.2.0: 44.0%), as judged by a model.
- `tools/expand_zh.py` writes more of them, and `eval/judge.py` measures it.
- The Chinese edition grows from 5 MB to about 11 MB, 2 MB of it for the network; every other edition grows by those 2 MB.

## 0.2.0

- In Chinese it now calls itself RustBot, written in Rust. It used to say PyBot and Python, like the program its rules come from.
- **Chinese answers more**: on 200 questions kept apart, 77.0% are answered right instead of 51.0%, and 10.5% wrong instead of 7.5%. What it answered before is unchanged, except for lines that may be a cry for help. Those questions are short and plain: of 461 freer messages, such as people type, a stricter judge found only 16% answered well.
- Facts on 7,819 people, 8,121 works and 4,839 places from [Wikidata](https://www.wikidata.org), with comparisons and follow-up questions.
- More ways of saying that someone is in danger are understood, and come before everything else. The new wording has not been reviewed by a professional.
- `eval/` measures how much is answered. The Chinese edition grows from about 2 MB to 5 MB.
- The other languages answer as before.

The files are named as in [0.1.0](https://github.com/eust-w/rustbot/releases/tag/v0.1.0): `rustbot-EDITION-SYSTEM`, in ten editions for eight systems. `SHA256SUMS` has the checksums. The programs are not signed, so macOS and Windows may ask before running them.

RustBot has answers for emergencies and crises, but rules miss things, and it is no substitute for a doctor or for emergency services.

## 0.1.0

The first release: a chatbot made of rules, in nine languages, written with reference to [pybot-cn](https://github.com/eust-w/pybot-cn).

- **English**, with rules translated from [PyBot](https://github.com/huggingface/pybot); no real difference was found in 76,295 turns.
- **Chinese**, ported from [pybot-cn](https://github.com/eust-w/pybot-cn).
- **Japanese, Korean, Spanish, French, German, Russian and Arabic**, with rules written for this project.
- Each line is answered in its own language. Names, and questions about capitals and dates, carry over from one language to another.

### Which file?

`rustbot-EDITION-SYSTEM`. The edition `multi` has all nine languages (25 MB); `en`, `zh`, `ja`, `ko`, `es`, `fr`, `de`, `ru` and `ar` have one (about 1 MB each, except `en`, 25 MB).

| System | File name ends in |
|---|---|
| Linux, x86_64 | `x86_64-unknown-linux-musl.tar.gz` |
| Linux, ARM64 | `aarch64-unknown-linux-musl.tar.gz` |
| Linux, ARMv7 | `armv7-unknown-linux-musleabihf.tar.gz` |
| Linux, RISC-V 64 | `riscv64gc-unknown-linux-musl.tar.gz` |
| macOS, Apple silicon | `aarch64-apple-darwin.tar.gz` |
| macOS, Intel | `x86_64-apple-darwin.tar.gz` |
| Windows, x86_64 | `x86_64-pc-windows-msvc.zip` |
| Windows, ARM64 | `aarch64-pc-windows-msvc.zip` |

`SHA256SUMS` has the checksums. The programs are not signed, so macOS and Windows may ask before running them.

### Please note

RustBot has answers for emergencies and crises, but rules miss things, and it is no substitute for a doctor or for emergency services. No native speaker has reviewed the seven languages written for this project, or their helpline numbers.
