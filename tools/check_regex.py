"""Compare the Rust `re` with CPython's on every pattern the original bot compiles.

    python3.13 tools/check_regex.py PYBOT_CHECKOUT [SHARD/SHARDS]

Imports the original, records each pattern `re` is handed while it loads, and runs each one over
lines taken from the bot's own source through both engines.
"""
import json, os, random, re, subprocess, sys, time

root = sys.argv[1]
shard, shards = map(int, (sys.argv[2] if len(sys.argv) > 2 else "0/1").split("/"))
sys.path.insert(0, root)
seen = {}
real = re._compile
def record(p, flags):
    out = real(p, flags)
    if isinstance(p, str):
        seen[(p, int(flags))] = out
    return out
re._compile = record
from bot import runtime  # noqa: E402
for line in ("hi im sam", "how long do i boil an egg", "my dad died", "what should i cook tonight"):
    runtime.turn(line, {})
re._compile = real

lines = set()
for folder, _, files in os.walk(os.path.join(root, "bot")):
    for name in files:
        if name.endswith(".py"):
            text = open(os.path.join(folder, name), encoding="utf-8").read()
            lines.update(m for m in re.findall(r'"([a-zA-Z][^"\\\n]{8,140})"', text))
lines = sorted(lines)
pick = random.Random(7)
wide = ["caf\u00e9 costs \u00a35 \u2014 it\u2019s fine", "", "\n", "Hello\nWorld  \n", "a\u0301 na\u00efve \u0130stanbul"]
work = [w for i, w in enumerate(sorted(seen)) if i % shards == shard]
rows = []
end = time.time() + 40
for p, flags in work:
    words = re.findall(r"[a-z]{4,}", p)
    near = [l for w in pick.sample(words, min(3, len(words))) for l in pick.sample(lines, 40) if w in l][:4]
    texts = pick.sample(lines, 10) + near + [" ".join(pick.sample(words, min(6, len(words))))] + pick.sample(wide, 2)
    rows.append((p, flags, texts))
q = lambda s: json.dumps(s, ensure_ascii=False).replace("\t", "\\t").replace("\u2028", "\\u2028")
probe = os.path.join(os.path.dirname(__file__), "../target/release/examples/re_probe")
feed = "".join("%d\t%s\t%s\n" % (f, q(p), "\t".join(map(q, t))) for p, f, t in rows)
start = time.time()
got = subprocess.run([probe], input=feed, capture_output=True, text=True).stdout.split("\n")
rust = time.time() - start
bad = n = 0
start = time.time()
for (p, flags, texts), out in zip(rows, got):
    c, want = seen[(p, flags)], ""
    for t in texts:
        n += 1
        for m in c.finditer(t):
            want += "".join("x," if m.start(g) < 0 else "%d-%d," % m.span(g) for g in range(c.groups + 1)) + ";"
        for m in (c.match(t), c.fullmatch(t)):
            want += ("n" if m is None else str(m.end())) + ";"
        want += "|"
    if want != out:
        bad += 1
        if bad <= 8:
            print("DIFF", flags, p[:300], "\n  want", want[:300], "\n  got ", out[:300])
print("%d patterns, %d searches, %d patterns differ; rust %.1fs (with compiling), python %.1fs" % (len(rows), n, bad, rust, time.time() - start))
