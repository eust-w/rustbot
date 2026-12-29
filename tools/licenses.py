"""Write THIRD-PARTY.txt: the licences of the crates that are compiled into the program.

    python3 tools/licenses.py

Run it again when Cargo.lock changes. The crates have to be downloaded (`cargo fetch`).
"""

import json
import pathlib
import subprocess

meta = json.loads(subprocess.check_output(["cargo", "metadata", "--format-version", "1", "--locked"]))
packages = {p["id"]: p for p in meta["packages"]}
nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}

# What the program links to: normal dependencies, on any system.
used, todo = set(), [i for i, p in packages.items() if p["name"] == "rustbot"]
while todo:
    i = todo.pop()
    if i not in used:
        used.add(i)
        todo += [d["pkg"] for d in nodes[i]["deps"] if any(k["kind"] is None for k in d["dep_kinds"])]

crates = sorted((packages[i] for i in used if packages[i]["source"]), key=lambda p: (p["name"], p["version"]))
texts, missing = {}, []
for p in crates:
    folder = pathlib.Path(p["manifest_path"]).parent
    found = [f for f in sorted(folder.rglob("*")) if f.is_file() and f.name.upper().startswith(("LICENSE", "LICENCE", "COPYING", "NOTICE", "UNLICENSE"))]
    title = f"{p['name']} {p['version']} ({p['license']}) {p['repository'] or ''}".rstrip()
    if not found:
        missing.append(title)
    for f in found:
        texts.setdefault(f.read_text("utf-8", "replace").replace("\r\n", "\n").strip(), []).append(title)

with open("THIRD-PARTY.txt", "w", encoding="utf-8", newline="\n") as out:
    out.write("RustBot contains the following software, under the licences given.\n")
    for text, titles in sorted(texts.items(), key=lambda t: t[1]):
        out.write("\n" + "=" * 80 + "\n" + "\n".join(dict.fromkeys(titles)) + "\n" + "-" * 80 + "\n" + text + "\n")
    if missing:
        out.write("\n" + "=" * 80 + "\nWithout a licence file of their own:\n" + "\n".join(missing) + "\n")
print(f"{len(crates)} crates, {len(texts)} texts, {len(missing)} without a file: {missing}")
