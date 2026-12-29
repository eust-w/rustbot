"""Draw docs/assets/demo.svg: a conversation with the program, as it really answers.

    python3 tools/demo.py target/release/rustbot
"""

import html
import subprocess
import sys
import unicodedata

LINES = [
    "hi, i'm Sam",
    "what's 15% of 80?",
    "我叫什么名字",
    "what's the capital of Australia?",
    "et du Canada ?",
    "じゃあ日本は？",
    "ich kann nicht schlafen, was hilft?",
    "¿cómo se dice perro en inglés?",
    "как меня зовут?",
]
LOGO = r"""    ____             __  ____        __
   / __ \__  _______/ /_/ __ )____  / /_
  / /_/ / / / / ___/ __/ __  / __ \/ __/
 / _, _/ /_/ (__  ) /_/ /_/ / /_/ / /_
/_/ |_|\__,_/____/\__/_____/\____/\__/""".split("\n")
WIDTH, COLUMNS, LEFT, STEP, SIZE = 860, 84, 28, 21, 14.5
SHOW, HOLD = 1.5, 5.0


def wide(c):
    return 2 if unicodedata.east_asian_width(c) in "WF" else 1


def wrap(text):
    """Lines of at most COLUMNS cells, broken at spaces where there are any."""
    out, line, cells = [], "", 0
    for word in text.split(" "):
        need = sum(map(wide, word)) + 1
        if line and cells + need > COLUMNS:
            out.append(line.rstrip())
            line, cells = "", 0
        line += word + " "
        cells += need
    return out + [line.rstrip()]


said = subprocess.run([sys.argv[1], "-s", "4"], input="\n".join(LINES) + "\n", capture_output=True, text=True, check=True)
replies = said.stdout.splitlines()
assert len(replies) == len(LINES), replies

total = SHOW * 2 * len(LINES) + HOLD
styles, body, y, step = [], [], 74, 0
for row in LOGO:
    body.append(f'<text class="logo" x="{LEFT}" y="{y}">{html.escape(row)}</text>')
    y += 18
y += 16


def show(kind, who, text):
    global y, step
    at = 100 * SHOW * step / total
    styles.append(f"@keyframes s{step}{{0%,{at:.2f}%{{opacity:0}}{at + 1:.2f}%,100%{{opacity:1}}}}.s{step}{{animation:s{step} {total}s infinite}}")
    first = True
    body.append(f'<g class="s{step}">')
    for row in wrap(f"{who}: {text}"):
        text = html.escape(row)
        if first:
            text = f'<tspan class="{kind}">{who}:</tspan>' + html.escape(row[len(who) + 1:])
        body.append(f'<text x="{LEFT}" y="{y}">{text}</text>')
        y += STEP
        first = False
    body.append("</g>")
    step += 1


for line, reply in zip(LINES, replies):
    show("user", "user", line)
    show("bot", "rustbot", reply)
    y += 8

height = y + 6
svg = f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} {height}" width="{WIDTH}" height="{height}" role="img" aria-label="A conversation with RustBot in seven languages">
<style>
text{{font:{SIZE}px ui-monospace,SFMono-Regular,Menlo,Consolas,"DejaVu Sans Mono","Noto Sans Mono CJK SC",monospace;fill:#d8dee6;white-space:pre}}
.logo{{fill:#f0883e;font-weight:700}}.user{{fill:#58a6ff;font-weight:700}}.bot{{fill:#f0883e;font-weight:700}}
{"".join(styles)}
@media (prefers-reduced-motion:reduce){{g{{animation:none!important}}}}
</style>
<rect width="{WIDTH}" height="{height}" rx="12" fill="#0d1117" stroke="#30363d"/>
<circle cx="26" cy="24" r="6" fill="#ff5f57"/><circle cx="46" cy="24" r="6" fill="#febc2e"/><circle cx="66" cy="24" r="6" fill="#28c840"/>
{chr(10).join(body)}
</svg>
"""
open("docs/assets/demo.svg", "w", encoding="utf-8", newline="\n").write(svg)
print("\n".join(f"{a}\n  {b}" for a, b in zip(LINES, replies)))
