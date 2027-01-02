<div align="center">

# RustBot

**A chatbot with no model in it.** Nine languages, one file, offline unless you say otherwise, no GPU — just rules, in Rust.

[![CI](https://github.com/eust-w/rustbot/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/eust-w/rustbot/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/eust-w/rustbot?color=f0883e)](https://github.com/eust-w/rustbot/releases/latest)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
[![Languages](https://img.shields.io/badge/languages-9-8957e5)](#languages)

**English** · [简体中文](README.zh-CN.md)

<img src="docs/assets/demo.svg" alt="A conversation with RustBot in seven languages" width="860">

</div>

RustBot is a chatbot made of rules, written with reference to [pybot-cn](https://github.com/eust-w/pybot-cn). It has no weights
and was never trained: every reply comes from a rule you can find, read and change.

## Highlights

- **Nine languages in one conversation.** Each line is answered in its own language, and your name and the subject carry over.
- **Runs anywhere.** One program for Linux, macOS and Windows, on x86, ARM and RISC-V. No Python and nothing to download later.
- **Private.** It uses no network unless you start it with `--online`, and forgets the conversation when it ends.
- **Online if you want.** It can [search the web, read pages, find code and work a browser](#online), always with the source.
- **Tiny if you want.** An edition with a single language other than English is 5 to 12 MB and answers in milliseconds.
- **Explainable.** `-v` names the module behind each reply, and `-s` makes the replies repeatable.
- **Checked.** English and Chinese were compared with the projects their rules come from, over hundreds of thousands of turns.

With `-v`, every reply shows the module it came from. Click for the [video](docs/assets/rustbot-demo.mp4).

<div align="center">

<a href="docs/assets/rustbot-demo.mp4"><img src="docs/assets/rustbot-demo.gif" alt="RustBot 0.2.0 answering in four languages, with the module behind each reply" width="860"></a>

</div>

## Install

**Linux and macOS**

```sh
curl -fsSL https://raw.githubusercontent.com/eust-w/rustbot/main/install.sh | sh
```

For a single language, add its code: `… | sh -s -- zh`. The script checks the download's checksum and installs to `~/.local/bin`.

**Windows**, in PowerShell (on ARM, replace `x86_64` by `aarch64`):

```powershell
irm https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-x86_64-pc-windows-msvc.zip -OutFile rustbot.zip
Expand-Archive rustbot.zip .
.\rustbot-multi-x86_64-pc-windows-msvc\rustbot.exe
```

**From source** (tested with Rust 1.100; the first build takes a few minutes):

```sh
cargo install --locked --git https://github.com/eust-w/rustbot rustbot
```

<details>
<summary><b>All downloads</b>: 10 editions for 8 systems</summary>

| System | CPU | `multi` | `en` | `zh` | `ja` | `ko` | `es` | `fr` | `de` | `ru` | `ar` |
|---|---|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|
| Linux | x86_64 | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-x86_64-unknown-linux-musl.tar.gz) |
| Linux | ARM64 | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-aarch64-unknown-linux-musl.tar.gz) |
| Linux | ARMv7 | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-armv7-unknown-linux-musleabihf.tar.gz) |
| Linux | RISC-V 64 | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-riscv64gc-unknown-linux-musl.tar.gz) |
| macOS | Apple silicon | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-aarch64-apple-darwin.tar.gz) |
| macOS | Intel | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-x86_64-apple-darwin.tar.gz) |
| Windows | x86_64 | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-x86_64-pc-windows-msvc.zip) |
| Windows | ARM64 | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-aarch64-pc-windows-msvc.zip) |

`multi` has all nine languages. The Linux programs are static and run on any distribution. Checksums are in
[SHA256SUMS](https://github.com/eust-w/rustbot/releases/latest/download/SHA256SUMS).

The programs are not signed. If macOS refuses one that a browser downloaded, run `xattr -d com.apple.quarantine rustbot`;
on Windows, choose "More info", then "Run anyway".

</details>

## Use

```sh
rustbot                                          # chat; /exit quits
rustbot -p "how long should i boil an egg"       # one reply
echo "法国的首都是哪里" | rustbot                    # one reply for each line
```

| Option | |
|---|---|
| `-p TEXT`, `--prompt TEXT` | Reply to this one message and exit |
| `-i`, `--interactive` | With `-p`: keep chatting after the first reply |
| `-l LANG`, `--lang LANG` | `auto` (the default) answers each line in its own language; a code such as `en` or `zh` uses only that one |
| `-o`, `--online` | Look things up on the web: [what it does and what it sends](#online) |
| `-a`, `--act` | As `-o`, and work web pages and programs as you tell it to |
| `-s N`, `--seed N` | Get the same wording again |
| `-v`, `--verbose` | Show the module behind each reply, and the time it took |

## Online

Not in 0.2.0 yet: for now this needs a build from source.

```sh
rustbot --online
```

The rules still answer first. With `--online`, RustBot also looks up what they cannot answer, and does as it is told:

| Say | It |
|---|---|
| `What is the Higgs boson?` | quotes Wikipedia or a web page, with the link |
| `search for …`, `open 2`, `more` | searches, opens a result, reads on |
| `weather in Paris tomorrow` | asks Open-Meteo |
| `how do I reverse a string in Python` | quotes the best answer on Stack Overflow, with its code |
| `find a terminal chatbot on GitHub`, `搜一下 npm 日期 包` | lists projects or libraries |

With `--act` it also works a browser of its own and your programs, one step for each line: `open https://… in the browser`,
`what's on the page`, `type … into the search box`, `click …`, `open Calculator`. This needs
[cua-driver](https://github.com/trycua/cua). Any button that may send, buy or change something waits for your yes.

There is no model here either: it quotes and does not sum up, and it makes no plans. Cries for help and lines about yourself are not
looked up. [Where questions go, and the limits](docs/online.md).

## Languages

| Language | Code | Where its rules come from | How it was checked |
|---|---|---|---|
| English | `en` | [PyBot](https://github.com/huggingface/pybot), translated function by function | 76,295 turns against the original |
| Chinese | `zh` | [pybot-cn](https://github.com/eust-w/pybot-cn), ported | 351,000 turns against the original, all the same |
| Japanese | `ja` | Written for RustBot | Hand-written tests |
| Korean, Spanish, French, German, Russian, Arabic | `ko` `es` `fr` `de` `ru` `ar` | Written for RustBot | Hand-written tests |

All of them do sums, units, dates and holidays, capitals, small talk, everyday questions, first aid and games, and remember
what you tell them. English knows by far the most.

## Performance

On an Apple silicon Mac, with the same conversation of 103 turns for both programs:

| | PyBot (Python 3.13) | RustBot |
|---|---:|---:|
| Start | 3.6 s | **0.15 s** |
| Average turn, English | about 0.42 s | **about 0.22 s** |
| Memory | 174 MB with all entries loaded | about 550 MB after four turns |

RustBot needs more memory for English, because its regular expressions are compiled. The other languages are far lighter: a
Chinese reply, start included, takes less than 10 ms and 14 MB, or up to 200 ms and 44 MB
the first time that its larger tables are needed.

| Edition | Program | Download |
|---|---:|---:|
| `multi` | 88 MB | 31 MB |
| `en` | 79 MB | 27 MB |
| `zh` | 12 MB | 5 MB |
| any other | about 5 MB | about 2 MB |

These are the sizes of the current source; 0.2.0 is smaller.

## How good is it?

It is not a language model, and says so when it does not know. On the 1,000 questions of
[SmolTalkBench](https://huggingface.co/datasets/HuggingFaceSwarms/SmolTalkBench) it wins **27.4% ± 1.4** against the reference
answers, as PyBot does: their replies there are identical. [How this was measured](docs/porting.md#胜率).

> [!IMPORTANT]
> RustBot has answers for emergencies and crises, but rules miss things. It is no substitute for a doctor or for emergency
> services. English and Chinese follow their originals. No professional has reviewed the
> [health and safety answers added to Chinese](docs/chinese.md#扩展层), and no native speaker has reviewed the rules or the
> [helpline numbers](docs/other-languages.md#求助电话) of the other languages.

## How it works

```mermaid
flowchart LR
    line([Your line]) --> router{Which language?}
    router -->|English| en[bot]
    router -->|Chinese| zh[bot_cn, then bot_cn_more]
    router -->|Japanese| ja[bot_ja]
    router -->|six others| intl[bot_intl]
    en & zh & ja & intl --> score[Every module proposes<br>replies with a score]
    score --> best([The best one is said])
```

What a reply would change in the memory only happens if it is the one said.

| Path | |
|---|---|
| `crates/cli` | The command line, language detection and the choice of engine |
| `crates/bot` | English, generated from PyBot by `tools/py2rs.py`; do not edit it by hand |
| `crates/bot_cn_more` | What Chinese has beyond pybot-cn: more everyday knowledge, facts from Wikidata, more ways to ask |
| `eval` | Questions to measure how much is answered: `python3 eval/run.py target/release/rustbot eval/zh-blind.txt` |
| `crates/bot_cn`, `crates/bot_ja`, `crates/bot_intl` | The other languages, written by hand; their knowledge is plain text in `data/` |
| `crates/rules` | What the handwritten engines share |
| `crates/pyrt` | Python's behaviour in Rust: regular expressions, set order, random numbers |

The documents are in Chinese: [analysis of PyBot](docs/pybot-analysis.md) · [the port](docs/porting.md) ·
[Chinese](docs/chinese.md) · [Japanese](docs/japanese.md) · [the other six languages](docs/other-languages.md)

## Contribute

The most useful help is from **native speakers**: tell us what RustBot misunderstands in your language in an
[issue](https://github.com/eust-w/rustbot/issues). Adding knowledge takes no Rust, only a few lines in a text file:

```text
T boil an egg                       the title
? \begg\b & \bboil                   the words to look for
= Six minutes for a runny yolk.     the reply
```

```sh
cargo test --release -p rules -p bot_cn -p bot_cn_more -p bot_ja -p bot_intl    # the handwritten engines, without the long English build
cargo test --release -p rustbot                                  # the whole program
tools/release.sh zh                                              # package an edition
```

To build with only some languages: `cargo build --release --no-default-features --features es,fr`.

## License

[Apache License 2.0](LICENSE). The English rules and texts come from [huggingface/pybot](https://github.com/huggingface/pybot)
(Apache-2.0, commit `24cbc0439e07`) and were converted to Rust. The Chinese ones come from
[eust-w/pybot-cn](https://github.com/eust-w/pybot-cn) (Apache-2.0), with character tables from
[OpenCC](https://github.com/BYVoid/OpenCC) (Apache-2.0). Facts on people, works and places come from
[Wikidata](https://www.wikidata.org) (CC0). The libraries in the program are listed in
[THIRD-PARTY.txt](THIRD-PARTY.txt).
