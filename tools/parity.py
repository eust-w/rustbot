"""Hold the port against the original, turn by turn.

    PYTHONHASHSEED=0 python3 tools/parity.py PYBOT_CHECKOUT [--turns 600] [--offset 0] [--jobs 8]

The lines come from the original's own comments and docstrings, which quote what people said to it.
Consecutive quotes are about one subject, so six in a row make a conversation; a few hand-written
conversations cover the edges. For every turn the reply, the module, every candidate and the whole
memory must be the same. Answers of the original are kept in target/parity, per day, because some
of them count from today's date.

Python 3.13 is the reference: the port follows its regular expressions, set order and random numbers.
Before 3.11 the original's own safety module fails on every line, for want of possessive quantifiers.
"""
import argparse
import collections
import concurrent.futures
import datetime
import hashlib
import io
import os
import re
import subprocess
import sys
import tokenize

HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
TRACE = os.environ.get("TRACE") or os.path.join(HERE, "target", "release", "examples", "trace")
CACHE = os.path.join(HERE, "target", "parity")

DRIVER = r'''
import random, sys
sys.path.insert(0, sys.argv[1])
from bot import runtime
out = open(sys.argv[2], "w", encoding="utf-8")
memory = {}
random.seed(1)
for line in open(0, encoding="utf-8", newline="\n"):
    line = line.rstrip("\n")
    if not line:
        memory = {}
        random.seed(1)
        continue
    got = runtime.turn(line, memory)
    found = [(c["module"], c["priority"], c["reply"]) for c in got["candidates"]]
    out.write("%r\t%r\t%r\t%r\n" % (got["reply"], got["module"], found, memory))
'''

EDGES = [
    ["hi", "how are you?", "what's your name?", "my name is Zoë", "what's my name?", "bye"],
    ["   ", "?", "!!!", "...", "a", "\U0001f600", "\U0001f600 I got the job! \U0001f389"],
    ["what is 12 * (3 + 4)?", "2**10", "1/0", "15% of 80", "sqrt of 2", "0.1 + 0.2", "9999999999 * 9999999999"],
    ["convert 10 miles to km", "72 f in c", "how many cups in a gallon", "5'11 in cm", "3 lbs in grams"],
    ["what day is it today?", "what day of the week is christmas", "how many days until new year",
     "how old am i if i was born in 1990", "what was the date 3 weeks ago"],
    ["\u4f60\u597d", "\u00bfC\u00f3mo est\u00e1s?", "Je m'appelle Ren\u00e9", "\u0130stanbul", "stra\u00dfe", "\u017f\u212a"],
    ["i have a dog called Rex", "he is 3 years old", "what is my dog called?", "how old is he?",
     "actually his name is Max", "what is my dog's name", "forget my dog", "do i have a dog?"],
    ["write me a poem about rain", "another one", "shorter", "write a haiku about cats", "make it funny"],
    ["give me a recipe for pancakes", "i'm vegan", "can i use oat milk instead", "how long does it take"],
    ["flip a coin", "roll a dice", "pick a number between 1 and 10", "tell me a joke", "another", "tell me a fact"],
    ["x" * 3000, "why? " * 200, "hello " * 300],
    ["tab\there", "quote ' and \" and \\ back", "nul-ish \x01\x7f\u200b\u00a0", "line\u2028separator"],
]


def quotes(checkout):
    """Every line the original's comments and docstrings quote, in the order they appear."""
    seen, out = set(), []
    for folder, dirs, files in os.walk(os.path.join(checkout, "bot")):
        dirs.sort()
        for file in sorted(files):
            if not file.endswith(".py"):
                continue
            with open(os.path.join(folder, file), encoding="utf-8") as f:
                source = f.read()
            text, last, fresh = [], -9, True
            for tok in tokenize.generate_tokens(io.StringIO(source).readline):
                if tok.type == tokenize.COMMENT:
                    text.append(("" if tok.start[0] == last + 1 else "\n\n") + tok.string.lstrip("#").strip())
                    last = tok.start[0]
                elif tok.type == tokenize.STRING and fresh and tok.string.startswith(('"""', 'r"""')):
                    text.append("\n\n" + tok.string.strip('r"') + "\n\n")
                fresh = tok.type in (tokenize.NEWLINE, tokenize.INDENT, tokenize.NL, tokenize.COMMENT)
            for block in re.split(r"\n\s*\n", " ".join(text)):
                for q in re.findall(r'(?<![\w"])"([^"]{2,400})"(?![\w"])', " ".join(block.split())):
                    if q not in seen and re.search(r"\w", q):
                        seen.add(q)
                        out.append(q)
    return out


def conversations(checkout):
    lines = quotes(checkout)
    talks = [lines[i:i + 6] for i in range(0, len(lines), 6)]
    # Spread a short run over the whole bot. The multiplier is a prime, so every one comes up.
    n = len(talks)
    return EDGES + [talks[i * 7919 % n] for i in range(n)]


def original(checkout, talk, cached=False):
    """The original's turns for each conversation in `talk`, from the cache when they are there."""
    text = "".join("\n".join(t) + "\n\n" for t in talk)
    key = hashlib.sha256((sys.version + DRIVER + text + str(datetime.date.today())).encode()).hexdigest()[:24]
    path = os.path.join(CACHE, key + ".txt")
    if cached and not os.path.exists(path):
        return None
    if not os.path.exists(path):
        env = dict(os.environ, PYTHONHASHSEED="0")
        subprocess.run([sys.executable, "-W", "ignore", "-c", DRIVER, checkout, path + ".part"], input=text.encode(), env=env, check=True,
                       cwd=CACHE)
        os.rename(path + ".part", path)
    with open(path, encoding="utf-8", newline="\n") as f:
        return f.read().split("\n")[:-1]


def port(talk):
    text = "".join("\n".join(t) + "\n\n" for t in talk)
    run = subprocess.run([TRACE], input=text.encode(), stdout=subprocess.PIPE)
    got = run.stdout.decode().split("\n")[:-1]
    return got + ["the port died: %d" % run.returncode] * bool(run.returncode)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("checkout")
    ap.add_argument("--turns", type=int, default=600)
    ap.add_argument("--offset", type=int, default=0, help="turns of the corpus to skip")
    ap.add_argument("--jobs", type=int, default=8)
    ap.add_argument("--show", type=int, default=12)
    ap.add_argument("--reference-only", action="store_true")
    ap.add_argument("--cached", action="store_true", help="only compare what the original has already answered")
    args = ap.parse_args()
    if sys.version_info[:2] != (3, 13):
        sys.exit("run this with Python 3.13")
    os.makedirs(CACHE, exist_ok=True)
    checkout = os.path.abspath(args.checkout)
    # Small batches cut the same way every time, so that a run reuses what an earlier one cached.
    talks = conversations(checkout)
    batches, at = [], 0
    for i in range(0, len(talks), 12):
        if args.offset <= at < args.offset + args.turns:
            batches.append(talks[i:i + 12])
        at += sum(map(len, talks[i:i + 12]))

    def both(batch):
        want = original(checkout, batch, args.cached)
        if want is None:
            return [], []
        return want, [] if args.reference_only else port(batch)

    fields = ("reply", "module", "candidates", "memory")
    wrong = collections.Counter()
    turns = bad = shown = 0
    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool:
        for batch, (want, got) in zip(batches, pool.map(both, batches)):
            if args.reference_only or not want:
                continue
            for n, (talk, i) in enumerate((t, i) for t in batch for i in range(len(t))):
                turns += 1
                mine = got[n] if n < len(got) else "missing"
                if mine == want[n]:
                    continue
                bad += 1
                a, b = want[n].split("\t"), (mine.split("\t") + [""] * 4)[:4]
                off = [f for f, x, y in zip(fields, a, b) if x != y]
                wrong.update(off)
                # What follows a difference in the same conversation is mostly its echo.
                if shown >= args.show or any(got[m:m + 1] != want[m:m + 1] for m in range(n - i, n)):
                    continue
                shown += 1
                print("--- after %r\n    said %r: %s" % ([l[:200] for l in talk[:i]], talk[i][:200], ", ".join(off)))
                for f, x, y in zip(fields, a, b):
                    if x != y:
                        at = next((k for k, (c, d) in enumerate(zip(x, y)) if c != d), min(len(x), len(y)))
                        print("    %s\n      original ..%s\n      port     ..%s"
                              % (f, x[max(0, at - 60):at + 140], y[max(0, at - 60):at + 140]), flush=True)
    if args.reference_only:
        return
    print("%d of %d turns differ %s" % (bad, turns, dict(wrong) if bad else ""))
    sys.exit(bad > 0)


if __name__ == "__main__":
    main()
