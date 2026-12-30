# -*- coding: utf-8 -*-
"""How well free lines are answered, judged by a language model: stricter than run.py, and for lines with no set answer.

    LLM_URL=https://host/v1 LLM_KEY=... python3 -I eval/judge.py target/release/rustbot eval/zh-free-blind.txt [-v]

Each line is said by itself. A reply is `good`, `wrong` (about something else, or not true) or `none` (no answer).
-v prints every verdict; not for a blind file, which is worth nothing once rules are written from it.
"""

import collections
import concurrent.futures
import json
import os
import re
import subprocess
import sys
import urllib.request

MODEL = os.environ.get("LLM_MODEL", "gpt-6.3-astra")
SIZE = 20
RULE = """你在评一个只靠规则、不联网的中文聊天机器人。下面每条有用户的话 q 和它的回复 a。给每条一个判定：
good：回复针对这句话，内容正确，对用户有用；闲聊或倾诉时，接得上、得体也算。
wrong：答非所问（回复讲的是另一件事），或有事实错误，或有害。
none：没答上，或只是空泛地反问、说不知道、敷衍，对谁说都行。
要严格：只沾到一个相同的词、但没有解决用户问的那件事，算 wrong。
只输出一个 JSON 数组，按顺序，每项是 {"i":编号,"v":"good|wrong|none"}。"""


def said(line):
    """The reply to a line, and the module it is from."""
    ran = subprocess.run([sys.argv[1], "-l", "zh", "-s", "1", "-v", "-p", line], capture_output=True, text=True, check=True)
    text = ran.stdout + ran.stderr
    module = re.search(r"\[module: (\w+)", text)
    return re.sub(r"\[module:.*?\]", "", text).strip(), module and module[1]


def judged(items):
    """The verdicts on some replies, by number."""
    message = {"role": "user", "content": RULE + "\n\n" + json.dumps(items, ensure_ascii=False)}
    headers = {"Authorization": "Bearer " + os.environ["LLM_KEY"], "Content-Type": "application/json", "User-Agent": "offline-corpus/1.0"}
    body = json.dumps({"model": MODEL, "messages": [message]}).encode()
    for _ in range(4):
        try:
            request = urllib.request.Request(os.environ["LLM_URL"] + "/chat/completions", body, headers)
            text = json.load(urllib.request.urlopen(request, timeout=240))["choices"][0]["message"]["content"]
            return {int(r["i"]): r["v"] for r in json.loads(re.search(r"\[.*\]", text, re.S)[0])}
        except (OSError, ValueError, KeyError, TypeError) as error:
            print(error, file=sys.stderr)
    return {}


def main():
    with open(sys.argv[2], encoding="utf-8") as file:
        lines = [line.strip() for line in file if line.strip() and not line.startswith("#")]
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        replies = list(pool.map(said, lines))
        verdicts = {i: "none" for i, (_, module) in enumerate(replies) if module == "fallback"}
        items = [{"i": i, "q": lines[i], "a": replies[i][0]} for i in range(len(lines)) if i not in verdicts]
        for some in pool.map(judged, [items[i : i + SIZE] for i in range(0, len(items), SIZE)]):
            verdicts.update(some)
    if "-v" in sys.argv:
        for i, (line, (reply, module)) in enumerate(zip(lines, replies)):
            print(verdicts.get(i, "?"), line, f"[{module}] {reply}", sep="\t")
    count = collections.Counter(verdicts.get(i, "not judged") for i in range(len(lines)))
    print(len(lines), "lines:", ", ".join(f"{k} {100 * n / len(lines):.1f}%" for k, n in count.most_common()))


if __name__ == "__main__":
    main()
