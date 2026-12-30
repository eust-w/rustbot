"""Hold the Chinese engine against pybot-cn's, turn by turn.

    PYTHONHASHSEED=0 python3 tools/parity_cn.py PYBOT_CN_CHECKOUT [--talks 4000] [--seed 1] [--jobs 4]

There is no record of what people said to pybot-cn, so the lines are made: the ones in its tests, its
tables put into questions, random strings that its own patterns match, and random mixtures of all of
them. Six make a conversation. For every turn the reply, the module, every candidate with its score and
the memory must be the same, with the clock set to the same time.

What the original says of itself is not kept: `RENAMED` puts RustBot's words for it before comparing.

The one known difference is a poet asked for by name when a line names two: the original takes
whichever comes first in a Python set, the port the one whose poem comes first in the table.
"""
import argparse
import collections
import concurrent.futures
import io
import os
import random
import re
import subprocess
import sys
import tokenize
import unicodedata

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TRACE = os.environ.get("TRACE_CN") or os.path.join(HERE, "target", "release", "examples", "trace_cn")
CLOCKS = ["2026-12-28T09:05:00", "2026-02-16T23:59:00", "2027-02-06T00:00:00", "2024-02-29T12:30:00"]

# What pybot-cn says of itself, and what RustBot says instead.
RENAMED = {
    "我叫 PyBot，中文版。我不是大模型，没有权重也没有训练，全靠 Python 写的规则来答话。":
        "我叫 RustBot。我不是大模型，没有权重也没有训练，全靠 Rust 写的规则来答话。",
    "英文部分来自 Hugging Face 开源的 PyBot，是一千多个智能体用 Python 规则写出来的；中文部分是这个项目新写的，同样只用规则。":
        "我是用 Rust 写的开源项目，参考了 pybot-cn。中文规则来自 pybot-cn，英文规则来自 Hugging Face 的 PyBot，都只用规则，没有模型。",
    "再做一个你自己用得上的脚本。我就是用它写的。":
        "再做一个你自己用得上的脚本。我自己是用 Rust 写的。",
    "我叫 PyBot，是个靠规则聊天的程序。":
        "我叫 RustBot，是个靠规则聊天的程序。",
}

DRIVER = r'''
import datetime, random, sys
sys.path.insert(0, sys.argv[1])
from bot_cn import runtime
from bot_cn.modules import calendar_cn
if len(sys.argv) > 2:
    calendar_cn.now = lambda: datetime.datetime.fromisoformat(sys.argv[2])
for stream in (sys.stdin, sys.stdout):
    stream.reconfigure(encoding="utf-8", newline="\n")
seen = []
runtime.propose, inner = lambda turn: seen.append(inner(turn)) or seen[-1], runtime.propose

def show(memory):
    out, user = [], memory.get("user", {})
    def put(key, value):
        if value not in (None, "", []):
            out.append("%s=%s;" % (key, ",".join(map(str, value)) if isinstance(value, list) else value))
    for key in "name surname city home job birthday pet age".split():
        put(key, user.get(key))
    put("others", ["%s:%s" % pair for pair in user.get("others", {}).items()])
    for key in "likes dislikes allergies notes".split():
        put(key, user.get(key))
    for key in "topic poem last_number riddles_seen".split():
        put(key, memory.get(key))
    put("slot", memory.get("slot") and ":".join(memory["slot"]))
    game = memory.get("game")
    if game:
        put("game", {"谜语": lambda: "谜语:%d" % game["index"], "猜数字": lambda: "猜数字:%d:%d" % (game["number"], game["tries"]),
                     "接龙": lambda: "接龙:%s:%s" % (game["last"], ",".join(game["used"]))}[game["name"]]())
    return "".join(out)

memory = {}
random.seed(1)
for line in sys.stdin:
    line = line.rstrip("\n")
    if not line:
        memory = {}
        random.seed(1)
        continue
    seen.clear()
    got = runtime.turn(line, memory)
    found = " | ".join("%d %s %s" % (r.score, r.module, r.text) for r in seen[-1])
    fields = [got["reply"], str(got["module"]), found, show(memory)]
    print("\t".join(f.translate({ord(c): " " for c in "\n\t\r\x85\u2028\u2029"}) for f in fields))
'''


def tested(checkout):
    """The Chinese strings in the original's tests."""
    with open(os.path.join(checkout, "tests", "test_cn.py"), encoding="utf-8") as f:
        source = f.read()
    for token in tokenize.generate_tokens(io.StringIO(source).readline):
        if token.type == tokenize.STRING and not token.string.startswith(('"""', "r")):
            yield token.string[1:-1]


def patterns(checkout):
    """Every pattern the engine has, parsed: the compiled ones, and those its functions use."""
    sys.path.insert(0, checkout)
    used, search = set(), {}

    def note(name):
        inner = getattr(re, name)
        search[name] = inner
        return lambda pattern, *args, **kw: used.add(getattr(pattern, "pattern", pattern)) or inner(pattern, *args, **kw)

    for name in ("search", "match", "fullmatch", "finditer", "compile", "sub"):
        setattr(re, name, note(name))
    from bot_cn import runtime
    for line in "你好 我叫小明 3+5等于几 今天几号 上一句 成语 100元打八折 帮我选a还是b 背首诗 猜数字 我有3个苹果还剩几个 苹果英文怎么说".split():
        runtime.turn(line, {})
    for name, inner in search.items():
        setattr(re, name, inner)
    for module in list(sys.modules.values()):
        if getattr(module, "__name__", "").startswith("bot_cn"):
            with open(module.__file__, encoding="utf-8") as f:
                tokens = tokenize.generate_tokens(io.StringIO(f.read()).readline)
                strings = [t.string for t in tokens if t.type == tokenize.STRING and "(?:" in t.string and "%s" not in t.string]
            used.update(eval(s) for s in strings)  # noqa: S307 - literals of the checkout being tested
    # A piece of a longer pattern may not parse by itself.
    trees = []
    for pattern in sorted(p for p in used if isinstance(p, str)):
        try:
            trees.append(re._parser.parse(pattern))
        except re.error:
            continue
    return trees


def example(tree, rng):
    """A random string that a parsed pattern matches, leaving its look-around out of account."""
    out = ""
    for op, value in tree:
        op = str(op)
        if op == "LITERAL":
            out += chr(value)
        elif op == "NOT_LITERAL":
            out += rng.choice("天a好")
        elif op == "ANY":
            out += rng.choice("我的猫很好吃3小明北京苹果,")
        elif op == "IN":
            ranges = [v for o, v in value if str(o) == "RANGE"]
            letters = [chr(v) for o, v in value if str(o) == "LITERAL"]
            kinds = {str(v) for o, v in value if str(o) == "CATEGORY"}
            if str(value[0][0]) == "NEGATE":
                out += rng.choice("小明白北京花朵苹果")
            elif letters and rng.random() < 0.7 or not (ranges or kinds):
                out += rng.choice(letters or ["天"])
            elif "CATEGORY_DIGIT" in kinds:
                out += rng.choice("0123456789")
            elif ranges:
                low, high = rng.choice(ranges)
                out += chr(rng.randint(low, high)) if high - low < 100 else rng.choice("红花大海人生平安")
            else:
                out += rng.choice("小a1")
        elif op == "BRANCH":
            out += example(rng.choice(value[1]), rng)
        elif op == "SUBPATTERN":
            out += example(value[-1], rng)
        elif op in ("MAX_REPEAT", "MIN_REPEAT"):
            low, high, inner = value
            out += "".join(example(inner, rng) for _ in range(rng.randint(low, min(int(high), low + 2))))
    return out


def lines(checkout, rng, count):
    """Endless lines, each from a source picked at random."""
    data = {}
    for name in os.listdir(os.path.join(checkout, "bot_cn", "data")):
        with open(os.path.join(checkout, "bot_cn", "data", name), encoding="utf-8") as f:
            data[name[:-4]] = [x.strip() for x in f if x.strip() and not x.startswith("#")]
    said = list(tested(checkout))
    trees = patterns(checkout)
    titles = [x[2:] for name in data for x in data[name] if x.startswith("T ")]
    row = lambda name: rng.choice(data[name]).split("|")
    number = lambda: rng.choice(["%d" % rng.randint(0, 200), "%.2f" % (rng.random() * 100), rng.choice("半一二两三四五六七八九十"),
                                 rng.choice(["一百零五", "三千五", "两万五", "三亿五千万", "十二", "一点五", "3.5万", "零", "1999", "2025"])])
    from bot_cn.modules import calendar_cn, units
    unit = lambda: rng.choice(list(units._UNITS))
    follow = "多久 要多久 为什么 还有吗 换一个 怎么做 注意什么 要多少 那呢 再来一个 提示 答案 不玩了 作者是谁 全诗 我叫什么 你记住了什么 忘了我吧 你刚才说什么 ok hello 😂 ？ 继续 不知道".split()
    words = "我 你 不 的 吗 呢 什么 怎么 多少 3 百 点 + ( ) % 年 月 日 斤 米 首都 日本 上一句 明月 成语接龙 猜谜语 答案 。 ， ？ 😂 a 零 / 0 ** 叫 喜欢 , 頭 發 ＡＢ １ 根号 平方 的平方 打折 乘 除以 -".split()
    names = "小明 小红 Tom 阿强 李雷 朵朵 旺财".split()
    make = [
        lambda: rng.choice(said), lambda: example(rng.choice(trees), rng), lambda: example(rng.choice(trees), rng),
        lambda: rng.choice(titles) + rng.choice(["", "", "怎么办", "是什么", "为什么", "？"]), lambda: rng.choice(follow), lambda: rng.choice(follow),
        lambda: "".join(rng.choice(words) for _ in range(rng.randint(1, 12))),
        lambda: row("countries")[0] + rng.choice(["的首都是哪里", "说什么语言", "用什么钱", "在哪个洲", "的货币是什么", "呢"]),
        lambda: "那" + rng.choice([row("countries")[0], row("provinces")[0], "明年", "2012年", "苹果", "中秋节"]) + "呢",
        lambda: row("provinces")[0] + rng.choice(["的省会", "有什么好吃的", "简称什么", "好玩的", "的特产是什么"]),
        lambda: row("provinces")[3] + rng.choice(["是哪个省的省会", "美食", "有什么好玩的"]),
        lambda: rng.choice(re.split("[,。]", row("poems")[3])) + rng.choice(["的下一句", "的上一句", "", "出自哪首诗", "下一句是什么"]),
        lambda: rng.choice(["背诵", "", "《", "谁写的"]) + row("poems")[0] + rng.choice(["", "》", "是谁写的"]),
        lambda: rng.choice(["背一首%s的诗", "%s有哪些作品", "来首%s的词"]) % row("poems")[1],
        lambda: rng.choice([row("idioms")[0], row("idioms")[0] + "是什么意思", "成语接龙", "说个成语"]),
        lambda: rng.choice(["猜个谜语", row("riddles")[1].split("/")[0], "猜数字", number(), "提示"]),
        lambda: rng.choice(rng.choice(data["words"]).split()).replace("%20", " ").split("=")[rng.randint(0, 1)] + rng.choice(["用英语怎么说", "是什么意思"]),
        lambda: number() + unit() + rng.choice(["等于多少", "是几", "换算成", "=多少"]) + unit(),
        lambda: number() + unit() + number() + unit() + "是多少" + unit(),
        lambda: "%s%s%s%s" % (rng.choice(["", "-", "计算"]), number(), rng.choice(["+", "加", "减", "×", "除以", "的", "和", "分之", "**", "到"]), number())
        + rng.choice(["", "等于几", "次方", "哪个大", "哪个小", "的最大公约数", "的最小公倍数", "随机选个数", "的平方", "%是多少"]),
        lambda: rng.choice(["%s是质数吗", "%s的阶乘", "%s分解质因数", "根号%s", "%s元打八五折", "%s度是多少华氏度", "%s天后是几号", "我今年%s岁"]) % number(),
        lambda: rng.choice(["", "2025年", "今年", "明年", "1890年", "2099年"]) + rng.choice(calendar_cn._NAMES.split("|")) + rng.choice(["是哪天", "还有几天", "星期几", "放假吗"]),
        lambda: "%d年%d月%d日" % (rng.randint(1, 9999) if rng.random() < 0.2 else rng.randint(1890, 2110), rng.randint(1, 13), rng.randint(1, 31))
        + rng.choice(["是星期几", "农历多少", "是什么节日", "还有几天", "是什么星座"]),
        lambda: rng.choice(["大前天", "明天", "下下周三", "上周日", "这周五", "3周后", "10天前", "5月20日", "12月25号"]) + rng.choice(["是几号", "农历", "什么节", "还有几天", "星期几"]),
        lambda: rng.choice(["%d年属什么", "%d年是闰年吗", "%d年2月有几天"]) % rng.randint(1880, 2120),
        lambda: rng.choice(["我叫%s", "我女儿叫%s", "我养了只猫叫%s", "我不叫小明，我叫%s", "我叫%s，今年30岁，喜欢跑步，是老师", "我朋友叫%s", "叫我%s吧", "记住%s的生日是3月5日"]) % rng.choice(names),
        lambda: rng.choice(["我喜欢", "我不喜欢", "我讨厌", "我对", "我住在", "我是", "我家在", "我最爱"]) + rng.choice(["香菜", "跑步", "花生过敏", "杭州", "北京人", "程序员", "猫", "你"]) + rng.choice(["", "，你呢", "吗", "。"]),
        lambda: rng.choice(["我想", "我觉得", "我今天", "我最近", "我打算"]) + rng.choice(["去旅行", "你很好", "很累", "吃了火锅", "换工作", "学英语"]),
        lambda: rng.choice(said) + rng.choice(["，", "。", ""]) + rng.choice(said), lambda: rng.choice(titles) + "，" + rng.choice(follow),
        lambda: rng.choice(said) * rng.randint(20, 60) + rng.choice(said),
    ]
    traditional = {pair[1]: pair[0] for x in data["t2s"] for pair in x.split()}
    # Unicode 16 assigns characters that are not in Python 3.13's tables; and a line is one line.
    odd = lambda c: unicodedata.category(c) in ("Cs", "Cn") or c in "\r\x0b\x0c\x1c\x1d\x1e\x85\u2028\u2029"
    for _ in range(count):
        line = rng.choice(make)()
        if rng.random() < 0.05:
            line = "".join(traditional.get(c, c) for c in line)
        line = "".join(c for c in line.replace("\n", " ") if not odd(c))
        yield line or " "


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("checkout")
    ap.add_argument("--talks", type=int, default=4000)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--jobs", type=int, default=4)
    ap.add_argument("--show", type=int, default=12)
    args = ap.parse_args()
    checkout = os.path.abspath(args.checkout)
    made = list(lines(checkout, random.Random(args.seed), args.talks * 6))
    talks = [made[i:i + 6] for i in range(0, len(made), 6)]
    size = max(1, len(talks) // (4 * args.jobs))
    batches = [(talks[i:i + size], CLOCKS[i // size % len(CLOCKS)]) for i in range(0, len(talks), size)]

    def both(batch):
        talk, clock = batch
        text = "".join("\n".join(t) + "\n\n" for t in talk).encode()
        env = dict(os.environ, PYTHONHASHSEED="0", NOW=clock, PYTHONDONTWRITEBYTECODE="1")
        runs = [[sys.executable, "-c", DRIVER, checkout, clock], [TRACE]]
        return [subprocess.run(r, input=text, env=env, stdout=subprocess.PIPE, check=True).stdout.decode().split("\n")[:-1] for r in runs]

    turns = bad = 0
    modules, shown = collections.Counter(), 0
    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        for (batch, clock), (want, got) in zip(batches, pool.map(both, batches)):
            said = [(talk, i) for talk in batch for i in range(len(talk))]
            assert len(want) == len(said) == len(got), (len(want), len(said), len(got))
            for (talk, i), a, b in zip(said, want, got):
                turns += 1
                for old, new in RENAMED.items():
                    a = a.replace(old, new)
                modules[a.split("\t")[1]] += 1
                if a == b:
                    continue
                bad += 1
                if shown < args.show:
                    shown += 1
                    print("--- at %s after %r\n    said %r" % (clock, [x[:80] for x in talk[:i]], talk[i][:300]))
                    for name, x, y in zip(("reply", "module", "candidates", "memory"), a.split("\t"), b.split("\t")):
                        if x != y:
                            at = next((k for k, (c, d) in enumerate(zip(x, y)) if c != d), min(len(x), len(y)))
                            print("    %s\n      original ..%s\n      port     ..%s" % (name, x[max(0, at - 40):at + 120], y[max(0, at - 40):at + 120]))
    print("%d of %d turns differ; answered by %s" % (bad, turns, dict(modules.most_common())))
    sys.exit(bad > 0)


if __name__ == "__main__":
    main()
