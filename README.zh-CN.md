<div align="center">

# RustBot

**没有模型的聊天机器人。** 九种语言，一个文件，默认不联网，不用显卡，全靠规则，用 Rust 写成。

[![CI](https://github.com/eust-w/rustbot/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/eust-w/rustbot/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/eust-w/rustbot?color=f0883e)](https://github.com/eust-w/rustbot/releases/latest)
[![License](https://img.shields.io/badge/license-Apache--2.0-blue)](LICENSE)
[![Languages](https://img.shields.io/badge/languages-9-8957e5)](#语言)

[English](README.md) · **简体中文**

<img src="docs/assets/demo.svg" alt="用七种语言与 RustBot 对话" width="860">

</div>

RustBot 是一个只靠规则的聊天机器人，参考了 [pybot-cn](https://github.com/eust-w/pybot-cn) 项目。
它没有权重，也没有训练过：每句回复都出自一条能找到、能读懂、能修改的规则。

## 特点

- **一段对话里九种语言。** 用什么语言说，就用什么语言答；名字和话题换了语言也还记得。
- **到处能跑。** Linux、macOS、Windows，x86、ARM、RISC-V 都有现成的程序，不需要 Python，也不用再下载别的东西。
- **不外传。** 不加 `--online` 就不联网，对话结束就忘。
- **想联网也行。** 能[搜网页、读网页、找代码、操作浏览器](#联网)，都附上来源。
- **可以很小。** 英文以外的单语言版只有 5 到 12 MB，几毫秒就能回答。
- **说得清来源。** `-v` 显示每句回复出自哪个模块，`-s` 让回复可以重现。
- **经过对比。** 英文和中文都与各自的规则来源逐轮对比过，共几十万轮。

加上 `-v`，每句回复都会显示出自哪个模块。点击可看[视频](docs/assets/rustbot-demo.mp4)。

<div align="center">

<a href="docs/assets/rustbot-demo.mp4"><img src="docs/assets/rustbot-demo.gif" alt="RustBot 0.2.0 用四种语言回答，并显示每句回复出自哪个模块" width="860"></a>

</div>

## 安装

**Linux 和 macOS**

```sh
curl -fsSL https://raw.githubusercontent.com/eust-w/rustbot/main/install.sh | sh
```

只要一种语言时加上代码：`… | sh -s -- zh`。脚本会核对校验和，装到 `~/.local/bin`。

**Windows**，在 PowerShell 里运行（ARM 电脑把 `x86_64` 换成 `aarch64`）：

```powershell
irm https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-x86_64-pc-windows-msvc.zip -OutFile rustbot.zip
Expand-Archive rustbot.zip .
.\rustbot-multi-x86_64-pc-windows-msvc\rustbot.exe
```

**从源码编译**，用 Rust 1.100 测试过，首次编译要几分钟：

```sh
cargo install --locked --git https://github.com/eust-w/rustbot rustbot
```

<details>
<summary><b>全部下载</b>：10 个版本，8 种系统和架构</summary>

| 系统 | 处理器 | `multi` | `en` | `zh` | `ja` | `ko` | `es` | `fr` | `de` | `ru` | `ar` |
|---|---|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|:-:|
| Linux | x86_64 | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-x86_64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-x86_64-unknown-linux-musl.tar.gz) |
| Linux | ARM64 | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-aarch64-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-aarch64-unknown-linux-musl.tar.gz) |
| Linux | ARMv7 | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-armv7-unknown-linux-musleabihf.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-armv7-unknown-linux-musleabihf.tar.gz) |
| Linux | RISC-V 64 | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-riscv64gc-unknown-linux-musl.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-riscv64gc-unknown-linux-musl.tar.gz) |
| macOS | Apple silicon | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-aarch64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-aarch64-apple-darwin.tar.gz) |
| macOS | Intel | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-x86_64-apple-darwin.tar.gz) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-x86_64-apple-darwin.tar.gz) |
| Windows | x86_64 | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-x86_64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-x86_64-pc-windows-msvc.zip) |
| Windows | ARM64 | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-multi-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-en-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-zh-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ja-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ko-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-es-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-fr-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-de-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ru-aarch64-pc-windows-msvc.zip) | [⬇](https://github.com/eust-w/rustbot/releases/latest/download/rustbot-ar-aarch64-pc-windows-msvc.zip) |

`multi` 包含全部九种语言。Linux 版是静态链接的，任何发行版都能用。校验和见
[SHA256SUMS](https://github.com/eust-w/rustbot/releases/latest/download/SHA256SUMS)。

程序没有签名。macOS 拒绝打开浏览器下载的程序时，运行 `xattr -d com.apple.quarantine rustbot`；
Windows 上选“更多信息”，再选“仍要运行”。

</details>

## 使用

```sh
rustbot                                 # 聊天，/exit 退出
rustbot -p "怎么煮鸡蛋"                    # 只回答一句
echo "法国的首都是哪里" | rustbot            # 每行输入对应一行回复
```

| 选项 | 作用 |
|---|---|
| `-p TEXT`, `--prompt TEXT` | 回复这一句后退出 |
| `-i`, `--interactive` | 与 `-p` 连用：第一句之后继续聊 |
| `-l LANG`, `--lang LANG` | `auto`（默认）按每句话的语言回答；写 `en`、`zh` 等代码则固定用一种 |
| `-o`, `--online` | 允许联网查资料：[会做什么、会发出什么](#联网) |
| `-a`, `--act` | 在 `-o` 之外，还能照你说的操作网页和程序 |
| `-s N`, `--seed N` | 固定措辞，便于重现 |
| `-v`, `--verbose` | 显示每句回复出自哪个模块、用了多久 |

## 联网

0.2.0 里还没有，现在要从源码编译才能用。

```sh
rustbot --online
```

还是先由规则回答。加了 `--online`，规则答不上来的会去查，也听下面这些吩咐：

| 你说 | 它会 |
|---|---|
| `希格斯玻色子是什么` | 摘维基百科或网页的原文，附链接 |
| `搜一下……`、`打开第二条`、`继续` | 搜索、打开结果、接着往下读 |
| `明天上海天气怎么样` | 查 Open-Meteo |
| `Rust 怎么反转字符串` | 摘 Stack Overflow 上票数最高的回答和代码 |
| `帮我找个 Rust 解析 JSON 的库`、`在 GitHub 上搜聊天机器人` | 列出项目或库 |

加 `--act` 还能操作一个单独的浏览器和你电脑上的程序，一句话一步：`用浏览器打开 https://…`、`页面上有什么`、
`在搜索框里输入……`、`点击……`、`打开计算器`。需要先装 [cua-driver](https://github.com/trycua/cua)。
凡是可能提交、付款或改动东西的按钮，都等你说“确认”才点。

这里同样没有模型：只摘原文，不会总结，也不会自己规划步骤。求助的话和你的私事不会拿去查。
[问题发给了谁、有哪些限制](docs/online.md)。

## 语言

| 语言 | 代码 | 规则来源 | 怎样验证 |
|---|---|---|---|
| 英文 | `en` | [PyBot](https://github.com/huggingface/pybot)，逐函数转译 | 与原版对比 76,295 轮 |
| 中文 | `zh` | 移植自 [pybot-cn](https://github.com/eust-w/pybot-cn) | 与原版对比 351,000 轮，全部相同 |
| 日文 | `ja` | 为本项目新写 | 手写的测试 |
| 韩、西、法、德、俄、阿 | `ko` `es` `fr` `de` `ru` `ar` | 为本项目新写 | 手写的测试 |

每种语言都会计算、单位、日期和节日、首都、闲聊、生活常识、急救和小游戏，也会记住你说过的事。英文懂的远比其他语言多。

## 性能

在 Apple 芯片的 Mac 上，两个程序跑同样的 103 轮对话：

| | PyBot（Python 3.13） | RustBot |
|---|---:|---:|
| 启动 | 3.6 秒 | **0.15 秒** |
| 英文平均每轮 | 约 0.42 秒 | **约 0.22 秒** |
| 内存 | 加载全部词条后 174 MB | 四轮后约 550 MB |

英文占的内存比原版多，因为正则表达式是编译过的。其他语言轻得多：中文回答一句，连启动在内不到 10 毫秒，占 14 MB；第一次用到大表时最多约 200 毫秒、44 MB。

| 版本 | 程序 | 下载 |
|---|---:|---:|
| `multi` | 88 MB | 31 MB |
| `en` | 79 MB | 27 MB |
| `zh` | 12 MB | 5 MB |
| 其他任意一种 | 约 5 MB | 约 2 MB |

这是当前源码的大小，0.2.0 要小一些。

## 水平如何

它不是语言模型，不知道的会直说。在 [SmolTalkBench](https://huggingface.co/datasets/HuggingFaceSwarms/SmolTalkBench) 的 1,000 道题上，
对参考答案的胜率是 **27.4% ± 1.4**，与 PyBot 相同，因为两者的回复逐字一致。[测法](docs/porting.md#胜率)。

> [!IMPORTANT]
> RustBot 能回应急救和求助，但规则总有漏掉的说法，不能代替医生或急救服务。
> 英文和中文沿用原版，中文新增的[健康和安全内容](docs/chinese.md#扩展层)、其他语言的规则和[求助电话](docs/other-languages.md#求助电话)都还没有专业人士或母语者审阅过。

## 原理

```mermaid
flowchart LR
    line([你说的话]) --> router{哪种语言？}
    router -->|英文| en[bot]
    router -->|中文| zh[bot_cn，再问 bot_cn_more]
    router -->|日文| ja[bot_ja]
    router -->|其他六种| intl[bot_intl]
    en & zh & ja & intl --> score[各模块提出回复<br>并打分]
    score --> best([说出得分最高的一句])
```

一句回复对记忆的改动，只有真的说出来才会生效。

| 路径 | 内容 |
|---|---|
| `crates/cli` | 命令行、语言判断、选择引擎 |
| `crates/bot` | 英文，由 `tools/py2rs.py` 从 PyBot 生成，**不要手改** |
| `crates/bot_cn`、`crates/bot_ja`、`crates/bot_intl` | 其他语言，手写；知识是 `data/` 里的文本 |
| `crates/bot_cn_more` | 中文在 pybot-cn 之外多会的：更多生活常识、来自 Wikidata 的事实、更多种问法 |
| `crates/rules` | 手写引擎共用的部分 |
| `eval` | 评测题，量一量能答上多少：`python3 eval/run.py target/release/rustbot eval/zh-blind.txt` |
| `crates/pyrt` | 用 Rust 重现的 Python 行为：正则、集合顺序、随机数 |

文档：[PyBot 分析](docs/pybot-analysis.md) · [复刻说明](docs/porting.md) · [中文](docs/chinese.md) ·
[日文](docs/japanese.md) · [其他六种语言](docs/other-languages.md)

## 参与

最需要**母语者**的帮助：哪句话它听不懂或答错了，请开一个 [issue](https://github.com/eust-w/rustbot/issues)。
添加知识不用写 Rust，在文本文件里加几行就行：

```text
T 水壶除水垢                    标题
? 水壶|热水壶 & 水垢|除垢          要找的词
= 水和白醋按一比一倒半壶……         回复
```

```sh
cargo test --release -p rules -p bot_cn -p bot_cn_more -p bot_ja -p bot_intl    # 手写的引擎，不用等英文编译
cargo test --release -p rustbot                                  # 整个程序
tools/release.sh zh                                              # 打包一个版本
```

只编译几种语言：`cargo build --release --no-default-features --features es,fr`。

## 许可

[Apache License 2.0](LICENSE)。英文规则和文本来自 [huggingface/pybot](https://github.com/huggingface/pybot)
（Apache-2.0，提交 `24cbc0439e07`），已转换为 Rust。中文规则和文本来自 [eust-w/pybot-cn](https://github.com/eust-w/pybot-cn)
（Apache-2.0），其中繁简对照表取自 [OpenCC](https://github.com/BYVoid/OpenCC)（Apache-2.0）。
人物、作品和地点的事实来自 [Wikidata](https://www.wikidata.org)（CC0）。
程序里用到的库见 [THIRD-PARTY.txt](THIRD-PARTY.txt)。
