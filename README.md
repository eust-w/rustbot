# RustBot

[PyBot](https://github.com/huggingface/pybot) 的 Rust 复刻：一个只靠规则的聊天机器人，没有权重，没有训练，会说英文和中文。
原版约 64 万行 Python，这里的 `bot` crate 覆盖了它的全部模块，编译成一个不依赖 Python 的可执行文件。
中文由 `bot_cn` crate 回答，移植自 [pybot-cn](https://github.com/eust-w/pybot-cn)。

```sh
cargo run --release            # 聊天；首次编译约需 2–3 分钟
```

```text
user: hi, i'm Sam
rustbot: Nice to meet you, Sam. What can I help with?
user: 我叫什么名字
rustbot: 你叫Sam。
user: 法国的首都是哪里
rustbot: 法国的首都是巴黎。
user: 那日本呢
rustbot: 日本的首都是东京。
```

## 单语言版和多语言版

每种语言是一个编译选项，默认全部包含。只要一种时，可执行文件里就只有那一种：

| 版本 | 编译命令 | 可执行文件 | 压缩包 |
|---|---|---:|---:|
| 多语言（默认） | `cargo build --release` | 73 MB | 25 MB |
| 仅英文 | `cargo build --release --no-default-features --features en` | 73 MB | 25 MB |
| 仅中文 | `cargo build --release --no-default-features --features zh` | 2.1 MB | 0.9 MB |

发布时用脚本打包，结果和校验和放在 `dist/`，不会上传：

```sh
tools/release.sh               # 三个版本都打
tools/release.sh zh            # 只打中文版
tools/release.sh --target TRIPLE en,zh   # 其他平台，需要装好对应的 Rust 目标和链接器
```

推送 `v0.1.0` 这样的标签（须与 `Cargo.toml` 的版本一致）时，GitHub Actions 会在 Linux、macOS 和 Windows 上
打出全部版本，放进一个草稿 Release，由人确认后再公开。

`rustbot --version` 会列出这个版本包含的语言。

## 用法

| 选项 | 作用 |
|---|---|
| `-p TEXT`, `--prompt TEXT` | 回复这一句后退出 |
| `-i`, `--interactive` | 与 `-p` 连用：第一句之后继续聊 |
| `-l LANG`, `--lang LANG` | `auto` 按每句话的语言回答（默认），`en`、`zh` 固定用一种；只能选编译进来的语言 |
| `-s N`, `--seed N` | 固定措辞的随机选择，便于复现 |
| `-v`, `--verbose` | 每次回复后显示出自哪个模块、用了多久 |

有输入重定向时，每行输入对应一行回复：`echo "how long should i boil an egg" | rustbot`。

## 仓库结构

| 路径 | 内容 |
|---|---|
| `crates/cli` | 命令行，对应原版的 `pybot.py`；`router.rs` 按语言选引擎 |
| `crates/bot_cn` | 中文引擎，手写；知识都在 `data/` 的文本里，可以直接编辑 |
| `crates/bot/src/runtime.rs` | 每一轮的调度，对应 `bot/runtime.py`，手写 |
| `crates/bot/src/{understanding,memory,knowledge,compose,modules}` | 规则本体，由 `tools/py2rs.py` 从原版逐函数转译，**不要手改** |
| `crates/bot/data` | 各模块的字面量（文本、正则、表），同样是生成的 |
| `crates/pyrt` | 手写的运行时：正则、集合顺序、随机数等 Python 语义 |
| `tools/release.sh` | 打包单语言版和多语言版 |
| `tools/parity.py` | 与原版逐轮对比 |
| `tools/parity_cn.py` | 中文引擎与 pybot-cn 逐轮对比 |
| `tools/check_regex.py` | 正则引擎与 CPython `re` 的对比 |
| `tools/winrate.py` | 用 LLM 裁判计算 SmolTalkBench 胜率 |

- [docs/pybot-analysis.md](docs/pybot-analysis.md)：对原版的详细分析
- [docs/porting.md](docs/porting.md)：复刻的做法、验证结果和已知差异
- [docs/chinese.md](docs/chinese.md)：中文支持：语言选择、添加知识、验证结果

## 许可

Apache License 2.0，见 [LICENSE](LICENSE)。规则、知识库与回复文本来自
[huggingface/pybot](https://github.com/huggingface/pybot)（Apache-2.0，机器人源自提交 `24cbc0439e07`），
已被转换为 Rust。
中文规则与文本来自 [eust-w/pybot-cn](https://github.com/eust-w/pybot-cn)（Apache-2.0），其中繁简对照表取自
[OpenCC](https://github.com/BYVoid/OpenCC)（Apache-2.0）。
