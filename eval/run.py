"""How much the program can answer: right, wrong, or an honest "I do not know".

    python3 eval/run.py target/release/rustbot eval/zh-dev.txt [-v]
    python3 eval/run.py target/release/rustbot eval/zh-blind.txt

A reply is right if it has in it what the line of the file asks for. That is a rough measure: a reply with
the right word in it can still be a poor one, so `-v` shows those that are not right, and `-vv` all.
"""

import collections
import concurrent.futures
import pathlib
import re
import subprocess
import sys

program, path, *more = sys.argv[1:]
lang = pathlib.Path(path).name.split("-")[0]
cases = [l.split(" | ", 2) for l in open(path, encoding="utf-8").read().splitlines() if l and not l.startswith("#")]


def ask(case):
    said = "\n".join(s.strip() for s in case[1].split(" > ")) + "\n"
    out = subprocess.run([program, "-l", lang, "-s", "1", "-v"], input=said, capture_output=True, text=True, check=True)
    # The modules go to standard error, a line for each reply.
    return out.stdout.splitlines()[-1], re.search(r"module: (\w+)", out.stderr.splitlines()[-1])[1]


with concurrent.futures.ThreadPoolExecutor(8) as pool:
    replies = list(pool.map(ask, cases))

table = collections.defaultdict(collections.Counter)
for (kind, line, wanted), (reply, module) in zip(cases, replies):
    result = "right" if re.search(wanted, reply) else "none" if module == "fallback" else "wrong"
    # Saying so is right for what nobody can know, and only for that.
    if module == "fallback" and kind != "不知道":
        result = "none"
    table[kind][result] += 1
    table["total"][result] += 1
    if "-vv" in more or "-v" in more and result != "right":
        print(f"{result:5} {line}\n      [{module}] {reply}")
print(f"{'':8}{'right':>7}{'wrong':>7}{'none':>7}{'of':>6}")
for kind, n in table.items():
    print(f"{kind:8}{n['right']:7}{n['wrong']:7}{n['none']:7}{sum(n.values()):6}")
n = table["total"]
print(f"right {100 * n['right'] / sum(n.values()):.1f}%, wrong {100 * n['wrong'] / sum(n.values()):.1f}%")
