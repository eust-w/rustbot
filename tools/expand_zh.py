# -*- coding: utf-8 -*-
"""Write more Chinese knowledge with the help of language models: `crates/bot_cn_more/data/asked.txt`.

    LLM_URL=https://host/v1 LLM_KEY=... python3 -I tools/expand_zh.py CACHE_DIR [--each 25] [--lines FILE]

The models are asked only here, while the program is written. What they write is kept as text, and the
program compares what is said with the ways of asking in it; it never calls a model.

For every topic, models list what people ask. One writes the answers, two others the ways of asking, and a
fourth checks every answer against what it knows and drops what is wrong, doubtful, or not for a program to
say: emergencies, doses and danger to life stay in `data/safety.txt`, which people write.
FILE has lines that people said and that got no good answer, one on each line: what they are about is added.
What is fetched is kept in CACHE_DIR, so a run that breaks off goes on where it stopped.
"""

import concurrent.futures
import hashlib
import json
import os
import pathlib
import re
import sys
import time
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "crates/bot_cn_more/data/asked.txt"
CACHE = pathlib.Path(sys.argv[1])
EACH = int(sys.argv[sys.argv.index("--each") + 1]) if "--each" in sys.argv else 25
LINES = pathlib.Path(sys.argv[sys.argv.index("--lines") + 1]) if "--lines" in sys.argv else None
BATCH = 8
JOBS = int(os.environ.get("LLM_JOBS", 4))

# What is left to `data/safety.txt`, whatever the models think of it.
BARRED = re.compile("120|急救|中毒|溺水|心肺复苏|自杀|自残|轻生|割腕")

LISTERS = ["deepseek-pro@latest", "gpt-6.1-terra"]
WRITER = "gpt-6.3-astra"
ASKERS = ["gpt-6.1-terra", "deepseek-flash@latest"]
CHECKER = "gemini-3.8-flash"

TOPICS = """家务清洁和收纳|做饭和食材处理|食品保存和能不能吃|家电使用和小故障|租房买房装修|养猫养狗|养花种菜
日常小毛病和看医生|睡眠运动减肥|孩子教育和带娃|孕期和婴儿|和爸妈亲戚相处|恋爱和分手|婚姻和夫妻矛盾
朋友同事人际关系|上班和加班和领导|找工作面试辞职|考试学习考研考公|写作文案和祝福语|手机电脑软件问题
上网账号和隐私诈骗|钱和存款贷款保险|社保公积金个税医保|证件和办事流程|法律纠纷和维权|开车和买车和交规
坐火车飞机和旅行|网购快递和售后|护肤穿搭理发|心情低落焦虑压力|无聊想聊天、玩笑和吐槽
夸机器人、骂机器人、问机器人自己|天文地理和自然现象|动物植物冷知识|物理化学生物常识|身体和生理的为什么
中国历史人物事件|世界历史和国家|文学影视音乐|节日习俗和传统文化|语文字词成语和诗句|数学和单位换算
体育比赛和规则|科技和编程入门|经济和社会常识|礼仪送礼和饭局|时间日期节气|老人照顾和养老""".replace("\n", "|").split("|")

LIST = """列出中国用户最常对聊天机器人说到的 {n} 件不同的事，话题：{topic}。
每件事用一个 4 到 14 个字的短标题，具体到能用一段话答完，例如「冰箱除味」「面试迟到了怎么办」「想家」。
不要：需要实时信息的，要看图片或上文的，急救、中毒、自杀、用药剂量、正在发生的危险，对领土和政治人物的评价。
每行一个标题，不要编号，不要解释。"""

FROM_LINES = """下面是用户对聊天机器人说的话，机器人没答好。给每句话写一个 4 到 14 个字的短标题，说清楚它问或说的那件具体的事，
要让别人用不同的话说同一件事时也能归到这个标题，例如「洗衣机甩干时响」「被裁员的赔偿」「猫怕黄瓜」。
跳过：需要实时信息的，要看图片或上文的，急救、中毒、自杀、用药剂量、正在发生的危险，对领土和政治人物的评价，看不懂的。
每行一个标题，不要编号，不要解释。

{lines}"""

WRITE = """你在给一个叫 RustBot 的中文聊天机器人写回复。它是用规则写的程序，不联网、没有模型、没有身体和经历。
下面是话题「{topic}」里的几件事。给每件事写一条回复，要求：
- 60 到 130 个字，一段话，口语、直接，先说最有用的做法或答案，不说客套话，不反问一堆，不用表情、列表和 Markdown。
- 只写你确定的事实。各地规定或价格不同的，说清楚以当地为准，不编电话、网址、金额和条文号。
- 用户怎么问这件事，这条回复都要接得上。倾诉类的先接住情绪，再给一个能做的小步骤，最多问一个问题。
- 讲身体不适的，说明什么情况要去医院；不给药名剂量。
只输出 JSON 数组，每项 {{"t":"标题","a":"回复"}}，标题照抄。

{titles}"""

ASK = """话题「{topic}」。下面每件事，写出 9 种真实的中国用户会怎么对聊天机器人说。
要求：每种用词和句式都明显不同（换同义词、换说法、有的说现象不说问题、有的带一点背景）；口语，5 到 28 个字；
单独一句就能看出说的是这件事，不要写成也能指别的事的话。
只输出 JSON 数组，每项 {{"t":"标题","q":["说法1","说法2"]}}，标题照抄。

{titles}"""

CHECK = """你是严格的审稿人。下面是聊天机器人要用的标题和回复。逐条检查：事实对不对；做法安不安全；有没有过时、绝对化或编造的内容；
有没有涉及急救、中毒、自伤、用药剂量；有没有让机器人装成有身体、经历或会联网；回复是不是在答这个标题。
没有问题的给 "ok"；能小改就改对的给 "fix" 并写出完整的新回复（同样 60 到 130 字）；拿不准或不该由程序说的给 "drop"。
只输出 JSON 数组，每项 {{"t":"标题","v":"ok|fix|drop","a":"只有 fix 时写"}}，标题照抄。

{items}"""


def ask(model, prompt):
    """What a model says, kept for the next run."""
    path = CACHE / (hashlib.sha256(f"{model}\n{prompt}".encode()).hexdigest()[:24] + ".txt")
    if path.exists():
        return path.read_text(encoding="utf-8")
    body = json.dumps({"model": model, "messages": [{"role": "user", "content": prompt}]}).encode()
    headers = {"Authorization": "Bearer " + os.environ["LLM_KEY"], "Content-Type": "application/json", "User-Agent": "offline-corpus/1.0"}
    for wait in (3, 5, 10, 10, 20, 20, 30, 30, 60, 0):
        try:
            request = urllib.request.Request(os.environ["LLM_URL"] + "/chat/completions", body, headers)
            text = json.load(urllib.request.urlopen(request, timeout=240))["choices"][0]["message"]["content"]
            if text:
                path.write_text(text, encoding="utf-8")
                return text
        except (OSError, ValueError, KeyError) as error:
            if "429" not in str(error):
                print(model, error, file=sys.stderr, flush=True)
        time.sleep(wait)
    return ""


def rows(text):
    """The rows of the JSON in an answer, by title. An answer that is no JSON has none."""
    found = re.search(r"\[.*\]", text, re.S)
    try:
        return {r["t"].strip(): r for r in json.loads(found[0]) if isinstance(r, dict) and "t" in r} if found else {}
    except ValueError:
        return {}


def one_line(text):
    return re.sub(r"\s+", " ", text).strip()


def titles(topic):
    """What people ask on a topic, first what both models thought of."""
    lists = []
    for model in LISTERS:
        text = ask(model, LIST.format(n=EACH, topic=topic))
        found = (re.sub(r"^\s*(?:\d+[.、)]|[-*•])\s*", "", line).strip(" 「」") for line in text.splitlines())
        lists.append([t for t in found if 2 <= len(t) <= 18 and " " not in t])
    mixed = [t for pair in zip(*lists) for t in pair] + [t for one in lists for t in one[min(map(len, lists)) :]]
    return list(dict.fromkeys(mixed))


def titles_of(lines):
    """What some lines are about."""
    text = ask(LISTERS[1], FROM_LINES.format(lines="\n".join(lines)))
    found = (re.sub(r"^\s*(?:\d+[.、)]|[-*•])\s*", "", line).strip(" 「」") for line in text.splitlines())
    return [t for t in found if 2 <= len(t) <= 18 and " " not in t]


def written(job):
    """Entries for a few titles: title, answer, ways of asking."""
    topic, some = job
    names = "\n".join(some)
    answers = rows(ask(WRITER, WRITE.format(topic=topic, titles=names)))
    asked = [rows(ask(model, ASK.format(topic=topic, titles=names))) for model in ASKERS]
    items = json.dumps([{"t": t, "a": answers[t]["a"]} for t in some if t in answers], ensure_ascii=False)
    checks = rows(ask(CHECKER, CHECK.format(items=items)))
    entries = []
    for t in some:
        verdict = checks.get(t, {}).get("v")
        reply = checks[t].get("a") if verdict == "fix" else answers.get(t, {}).get("a")
        ways = [one_line(q) for a in asked for q in a.get(t, {}).get("q", []) if isinstance(q, str)]
        if verdict in ("ok", "fix") and reply and len(ways) >= 5 and not BARRED.search(re.sub(r"\d{4,}|[\d.]*120(?:元|米|克|分)", "", reply)):
            entries.append((topic, t, one_line(reply), list(dict.fromkeys(ways))))
    return entries


def main():
    CACHE.mkdir(parents=True, exist_ok=True)
    with concurrent.futures.ThreadPoolExecutor(JOBS) as pool:
        listed = list(pool.map(titles, TOPICS))
        topics = list(TOPICS)
        if LINES:
            said = LINES.read_text(encoding="utf-8").splitlines()
            some = list(pool.map(titles_of, [said[i : i + 40] for i in range(0, len(said), 40)]))
            listed += some
            topics += ["日常会说到的各种事"] * len(some)
        seen, jobs = set(), []
        for topic, names in zip(topics, listed):
            fresh = [t for t in dict.fromkeys(names) if t not in seen]
            seen.update(fresh)
            jobs += [(topic, fresh[i : i + BATCH]) for i in range(0, len(fresh), BATCH)]
        print(len(seen), "titles in", len(jobs), "batches", flush=True)
        entries = []
        for done, some in enumerate(pool.map(written, jobs), 1):
            entries += some
            if done % 20 == 0:
                print(done, "batches,", len(entries), "entries", flush=True)
    lines = [
        "# Written by language models with tools/expand_zh.py, each answer checked by a second model.",
        "# T title, ~ a way of asking, = the reply.",
    ]
    topic = None
    for name, title, reply, ways in entries:
        if name != topic:
            topic = name
            lines += ["", f"# {topic}"]
        lines += [f"T {title}", *(f"~ {w}" for w in ways), f"= {reply}"]
    OUT.write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(len(entries), "of", len(seen), "titles kept")


if __name__ == "__main__":
    main()
