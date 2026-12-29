# RustBot

[PyBot](https://github.com/huggingface/pybot) 的 Rust 复刻：一个只靠规则的英文聊天机器人，没有权重，没有训练。
原版约 64 万行 Python，这里的 `bot` crate 覆盖了它的全部模块，编译成一个不依赖 Python 的可执行文件。

```sh
cargo run --release            # 聊天；首次编译约需 2–3 分钟
```

```text
user: hi, i'm Sam
rustbot: Nice to meet you, Sam. What can I help with?
```

| 选项 | 作用 |
|---|---|
| `-p TEXT`, `--prompt TEXT` | 回复这一句后退出 |
| `-i`, `--interactive` | 与 `-p` 连用：第一句之后继续聊 |
| `-s N`, `--seed N` | 固定措辞的随机选择，便于复现 |
| `-v`, `--verbose` | 每次回复后显示出自哪个模块、用了多久 |

有输入重定向时，每行输入对应一行回复：`echo "how long should i boil an egg" | rustbot`。

## 仓库结构

| 路径 | 内容 |
|---|---|
| `crates/cli` | 命令行，对应原版的 `pybot.py` |
| `crates/bot/src/runtime.rs` | 每一轮的调度，对应 `bot/runtime.py`，手写 |
| `crates/bot/src/{understanding,memory,knowledge,compose,modules}` | 规则本体，由 `tools/py2rs.py` 从原版逐函数转译，**不要手改** |
| `crates/bot/data` | 各模块的字面量（文本、正则、表），同样是生成的 |
| `crates/pyrt` | 手写的运行时：正则、集合顺序、随机数等 Python 语义 |
| `tools/parity.py` | 与原版逐轮对比 |
| `tools/check_regex.py` | 正则引擎与 CPython `re` 的对比 |
| `tools/winrate.py` | 用 LLM 裁判计算 SmolTalkBench 胜率 |

- [docs/pybot-analysis.md](docs/pybot-analysis.md)：对原版的详细分析
- [docs/porting.md](docs/porting.md)：复刻的做法、验证结果和已知差异

## 许可

Apache License 2.0，见 [LICENSE](LICENSE)。规则、知识库与回复文本来自
[huggingface/pybot](https://github.com/huggingface/pybot)（Apache-2.0，机器人源自提交 `24cbc0439e07`），
已被转换为 Rust。
