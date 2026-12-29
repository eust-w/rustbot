# 复刻说明

## 做法

原版的 11,000 个函数里，规则和文本就是产品本身，改写任何一条都可能改变回复。因此分成两部分：

- **手写**：运行时 `crates/pyrt`、每轮调度 `crates/bot/src/runtime.rs`、热点函数 `crates/bot/src/hot.rs`、命令行 `crates/cli`。
- **转译**：`tools/py2rs.py` 把原版每个模块译成一个 Rust 模块，每个 Python 函数对应一个 Rust 函数，保留名字和文档注释；
  字面量放进 `crates/bot/data`。遇到不认识的语法直接报错，不会悄悄跳过。

代价要说清楚：转译出来的约 48 万行 Rust 是在动态值（`Value`）上运行的，读起来像 Python，不是地道的 Rust。
可执行文件不需要 Python，里面也没有 Python 解释器。

重新生成（需要原版仓库和 Python 3.13）：

```sh
PYTHONHASHSEED=0 python3.13 tools/py2rs.py /path/to/pybot
```

## 以哪个 Python 为准

以 **CPython 3.13、`PYTHONHASHSEED=0`** 为准。以下几点会影响回复，所以逐一对齐：

- `re`：自写的回溯引擎，按 sre 的规则匹配，含占有量词、环视、反向引用；
- 集合的遍历顺序，包括字符串哈希（SipHash-1-3）和表的扩容方式；
- `random`：梅森旋转算法及 `choice`、`sample` 的取法；
- `str`、`repr`、格式化、舍入、日期、分数和十进制；
- 1000 层的递归上限。

不选 3.9 是因为原版的安全模块在 3.11 之前不工作，见[分析](pybot-analysis.md#问题)。

原版在没有设置 `PYTHONHASHSEED` 时，集合顺序每次启动都不同，个别回复会随之变化；复刻版固定为 0 的情形。

## 验证

`tools/parity.py` 从原版的注释和文档字符串里取出引用的用户原话（约 7.6 万句），每 6 句组成一段对话，
另加手写的边界情形（空白、表情、超长输入、算术、日期、中文、控制字符等）。
每一轮比较四样：回复、模块、**所有**候选、整份记忆的 `repr`。

| 检查 | 结果 |
|---|---|
| 逐轮对比（全部语料） | 76,295 轮，没有真正的差异，见下 |
| 正则对比：原版编译的全部模式 | 14,539 个模式、197,358 次搜索，0 个不同 |
| 命令行管道模式 `-s 0` | 5 行样例输出与原版逐字节相同 |
| Rust 测试 | 运行时 7 个、命令行 21 个，全部通过 |

```sh
cargo build --release --workspace --examples --bins
PYTHONHASHSEED=0 python3.13 tools/parity.py /path/to/pybot --turns 600
python3.13 tools/check_regex.py /path/to/pybot 0/8
cargo test --release -p pyrt -p rustbot
```

对比时先运行原版，再运行复刻版，所以报时和“还有几天”会因为中间隔了一分钟或跨过零点而不同。
76,295 轮里有 17 轮（6 段对话）属于这种情况；让两版同时重跑这 6 段，全部一致。

没有覆盖的部分：对比在 2026-12-28 和 29 日两天完成，依赖当天日期的回复在别的日期没有验证；与原版的对比只在 macOS（Apple 芯片）上做过，其他系统只跑了 Rust 测试。

## 胜率

在 [SmolTalkBench](https://huggingface.co/datasets/HuggingFaceSwarms/SmolTalkBench) 的全部 1,000 道单轮题上，
原版和复刻版的输出（回复、模块、候选、记忆）逐字节相同，所以裁判只需打一次分，结果同时属于两者：

| 题组 | 题数 | 胜率（± 标准误） | 不计长度惩罚 |
|---|---:|---:|---:|
| everyday | 834 | 27.9% ± 1.5 | 28.3% |
| school | 166 | 25.2% ± 3.3 | 25.2% |
| 合计 | 1,000 | **27.4% ± 1.4** | 27.7% |

原版公布的是 26%，差距在误差范围内。

方法照数据集说明：AlpacaEval 2.0 的加权裁判（取裁判选中该回复的概率，两份回答的先后由题目固定），
回复比参考答案长 500 字符以上时最多算平局。与说明不同或无法确认的地方：

- 说明指定的裁判是 DeepSeek-V4.1-Flash。这里用的是一个第三方接口上名为 `deepseek-flash` 的模型，接口没有给出具体版本。
- 裁判的 `temperature` 用 1，因为该接口在 0 时只返回 0 或 1 的概率。
- 每题用空记忆和随机种子 1，原版评测用的种子不清楚。

前 200 题重复打分一次，不计长度惩罚的平均分是 27.0%（第一次 27.9%），有 7 题的胜负翻转。

```sh
# 题目每行一条，条目之间空一行，这样每题都是新对话
target/release/examples/trace < prompts.txt > replies.tsv
JUDGE_API_KEY=... python3 tools/winrate.py gold.json replies.tsv alpaca_eval_clf.txt judged.jsonl \
    --url https://host/v1 --model MODEL
```

## 速度

同一台机器，同样 103 轮对话，输出相同：

| | Python 3.13 | Rust |
|---|---:|---:|
| 启动 | 3.6 秒 | 0.15 秒 |
| 每轮平均 | 约 0.42 秒 | 约 0.22 秒 |
| 内存 | 加载全部词条后 174 MB | 四轮后约 550 MB |

内存更高，主要是编译后的正则占用较大，它们在首次使用时才编译。

## 有意的不同

- 命令行显示的名字是 RustBot：标志、标语和 `rustbot: ` 前缀。选项和行为与原版相同。
- `lookup` 的三个查找函数前面多了一层缓存，只影响速度。
- 生成器一次算完，字典视图是快照；对比中没有发现因此产生的差异。
- 原版的缺陷照样保留，例如 `memory_store` 中未定义的名字仍然产生 `NameError` 并被忽略。

## 排查

- `RUSTBOT_DEBUG=1`：打印导入失败和出错的模块。
- `RUSTBOT_DEBUG=raises`：打印运行时产生的每一个异常。规则会吞掉很多异常，原版没有而这里有的，就是运行时的缺口。
- `cargo run --release -p bot --example call bot.memory.guest found "i hate mushrooms"`：单独调用一个函数。
- 改 `pyrt` 时用 `--profile quick`，增量编译约半分钟。
