"""Import facts from Wikidata (CC0) for the Chinese extension, `crates/bot_cn_more/data/facts/`.

    python3 -I tools/wikidata.py CACHE_DIR

People, works, places and chemical elements that many Wikipedias have an article on. What is fetched is
kept in CACHE_DIR, so a run that breaks off goes on where it stopped; an empty directory fetches anew.
The files are only read by the program when it is built: nothing is looked up at run time.
"""

import concurrent.futures
import datetime
import http.client
import json
import pathlib
import re
import sys
import time
import urllib.parse
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
OUT = ROOT / "crates/bot_cn_more/data/facts"
CACHE = pathlib.Path(sys.argv[1])
BATCH = 200
# Places whose status is disputed: the program takes no side, so it says nothing on them.
SKIPPED = {"Q865"}


def ask(query):
    """The rows of a query. The service is often busy, so it is asked more than once."""
    data = urllib.parse.urlencode({"query": query}).encode()
    headers = {"User-Agent": "offline-facts-import/1.0", "Accept": "application/sparql-results+json"}
    for wait in (5, 10, 20, 40, 60, 0):
        try:
            request = urllib.request.Request("https://query.wikidata.org/sparql", data=data, headers=headers)
            rows = json.load(urllib.request.urlopen(request, timeout=90))["results"]["bindings"]
            return [{k: v["value"].replace("http://www.wikidata.org/entity/", "") for k, v in r.items()} for r in rows]
        except (OSError, ValueError, http.client.HTTPException) as error:
            last = error
            time.sleep(wait)
    raise SystemExit(f"{last}\n{query[:300]}")


def cached(name, fetch):
    path = CACHE / f"{name}.json"
    if not path.exists():
        rows = fetch()
        path.write_text(json.dumps(rows, ensure_ascii=False), encoding="utf-8")
        print(name, len(rows), flush=True)
    return json.loads(path.read_text(encoding="utf-8"))


# What to take: people by how many Wikipedias have them, in slices that the service has time for.
def famous(where, slices):
    rows = []
    for low, high in zip(slices, slices[1:]):
        rows += ask('SELECT DISTINCT ?p ?n WHERE { hint:Query hint:optimizer "None". ?p wikibase:sitelinks ?n. hint:Prior hint:rangeSafe true. '
                    f"FILTER(?n >= {low} && ?n < {high}) {where} }}")
    return rows


CHINA = "wd:Q148 wd:Q13426199 wd:Q9903 wd:Q8733 wd:Q7462 wd:Q9683 wd:Q7209 wd:Q7183 wd:Q7313 wd:Q865 wd:Q8646 wd:Q320930 wd:Q7405 wd:Q35216"
CITY = "wd:Q515 wd:Q1549591 wd:Q5119 wd:Q1637706 wd:Q200250 wd:Q208511 wd:Q1093829 wd:Q747074 wd:Q262166 wd:Q42744322 wd:Q174844 wd:Q1907114 wd:Q1066984 wd:Q51929311 wd:Q15253706 wd:Q748149 wd:Q486972 wd:Q3957 wd:Q484170"
LISTS = {
    "people": lambda: famous("?p wdt:P31 wd:Q5.", [66, 71, 77, 84, 93, 105, 125, 160, 400]),
    "chinese": lambda: ask(f"SELECT DISTINCT ?p ?n WHERE {{ VALUES ?c {{ {CHINA} }} ?p wdt:P27 ?c; wdt:P31 wd:Q5; wikibase:sitelinks ?n. FILTER(?n >= 14) }}")
    # Those of dynasties with no item of their own as a country.
    + ask("SELECT DISTINCT ?p ?n WHERE { ?p wdt:P172 wd:Q42740; wdt:P31 wd:Q5; wikibase:sitelinks ?n. FILTER(?n >= 14) }"),
    "cities": lambda: famous(f"?p wdt:P17 ?c; wdt:P1082 ?x; wdt:P31 ?t. VALUES ?t {{ {CITY} }}", [70, 80, 95, 115, 140, 500]),
    "books": lambda: ask("SELECT DISTINCT ?p ?n WHERE { ?p wdt:P50 ?a; wikibase:sitelinks ?n. FILTER(?n >= 25) }"),
    "films": lambda: ask("SELECT DISTINCT ?p ?n WHERE { ?p wikibase:sitelinks ?n. FILTER(?n >= 38) ?p wdt:P57 ?a. }"),
    "paintings": lambda: ask("SELECT DISTINCT ?p ?n WHERE { ?p wdt:P31 wd:Q3305213; wdt:P170 ?a; wikibase:sitelinks ?n. FILTER(?n >= 12) }"),
    "zhworks": lambda: ask("SELECT DISTINCT ?p ?n WHERE { VALUES ?x { wd:Q7850 wd:Q9192 wd:Q727694 wd:Q24841726 wd:Q37041 wd:Q148 wd:Q8646 wd:Q865 } "
                           "?p wdt:P407|wdt:P364|wdt:P495 ?x. ?p wdt:P50|wdt:P57 ?a. ?p wikibase:sitelinks ?n. FILTER(?n >= 5) }"),
    "countries": lambda: ask("SELECT DISTINCT ?p ?n WHERE { ?p wdt:P31 wd:Q3624078; wikibase:sitelinks ?n. }"),
    "mountains": lambda: ask("SELECT DISTINCT ?p ?n WHERE { ?p wdt:P2044 ?h; wdt:P31/wdt:P279* wd:Q8502; wikibase:sitelinks ?n. FILTER(?n >= 20) }"),
    "rivers": lambda: ask("SELECT DISTINCT ?p ?n WHERE { ?p wdt:P2043 ?h; wdt:P31/wdt:P279* wd:Q4022; wikibase:sitelinks ?n. FILTER(?n >= 25) }"),
}

LABEL = """OPTIONAL { %(x)s rdfs:label ?%(n)s1 FILTER(lang(?%(n)s1) = "zh-cn") }
 OPTIONAL { %(x)s rdfs:label ?%(n)s2 FILTER(lang(?%(n)s2) = "zh-hans") } OPTIONAL { %(x)s rdfs:label ?%(n)s3 FILTER(lang(?%(n)s3) = "zh") }
 BIND(COALESCE(?%(n)s1, ?%(n)s2, ?%(n)s3) AS ?%(n)s)"""
DESCRIBED = LABEL.replace("rdfs:label", "schema:description")


def details(name, ids, query):
    """A query on every one of the items, many at a time."""
    batches = [ids[i:i + BATCH] for i in range(0, len(ids), BATCH)]

    def one(n):
        values = " ".join(f"wd:{p}" for p in batches[n])
        return cached(f"{name}-{n}", lambda: ask(query.replace("%IDS%", f"VALUES ?p {{ {values} }}")))

    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        return [row for rows in pool.map(one, range(len(batches))) for row in rows]


def links(prop):
    """What an item is linked to by a property, by name."""
    return f"SELECT ?p ?o ?v WHERE {{ %IDS% ?p wdt:{prop} ?o. {LABEL % {'x': '?o', 'n': 'v'}} FILTER(BOUND(?v)) }}"


def famous_links(prop):
    """`links`, with how well known each is."""
    return links(prop).replace("SELECT ?p ?o ?v WHERE", "SELECT ?p ?o ?v ?m WHERE").replace("FILTER(BOUND", "?o wikibase:sitelinks ?m. FILTER(BOUND")


def amount(prop, value="psn"):
    """A quantity with the year it holds for, in SI units; `psv` for one without a unit."""
    return (f"SELECT ?p ?v ?t WHERE {{ %IDS% ?p p:{prop} ?s. ?s a wikibase:BestRank; {value}:{prop}/wikibase:quantityAmount ?v. "
            "OPTIONAL { ?s pq:P585 ?t } }")


def dates(prop):
    return (f"SELECT ?p ?t ?e WHERE {{ %IDS% ?p p:{prop} ?s. ?s a wikibase:BestRank; psv:{prop} ?x. "
            "?x wikibase:timeValue ?t; wikibase:timePrecision ?e. }")


SIMPLE = {}
for pair in " ".join(l for l in (ROOT / "crates/bot_cn/data/t2s.txt").read_text(encoding="utf-8").splitlines() if not l.startswith("#")).split():
    SIMPLE[pair[0]] = pair[1]
SIMPLE["著"] = "著"


def simple(text):
    """Simplified, on one line, and without what separates the columns."""
    text = "".join(SIMPLE.get(c, c) for c in text)
    return re.sub(r"[\s|/]+", " ", text).strip()


def when(row):
    """`1879-3-14`, `1564` or `-551`, by how exactly it is known; nothing if not to the year."""
    m = re.match(r"(-?\d+)-(\d\d)-(\d\d)", row["t"])
    if not m or int(row["e"]) < 9:
        return ""
    year, month, day = map(int, m.groups())
    # The service counts a year 0, which is 1 BC. Before the Gregorian calendar, days are not what books say.
    year = year if year > 0 else year - 1
    return f"{year}-{month}-{day}" if int(row["e"]) >= 11 and year > 1582 else str(year)


def main():
    lists = {name: {r["p"]: int(r["n"]) for r in cached(name, fetch)} for name, fetch in LISTS.items()}
    kinds = {
        "people": ["people", "chinese"],
        "works": ["books", "films", "paintings", "zhworks"],
        "places": ["countries", "cities", "mountains", "rivers"],
    }
    columns = {
        "people": {"born": dates("P569"), "died": dates("P570"), "nation": links("P27"), "job": links("P106"), "spouse": links("P26"), "tall": amount("P2048")},
        "works": {"author": links("P50"), "director": links("P57"), "painter": links("P170"), "published": dates("P577"), "cast": famous_links("P161")},
        "places": {"country": links("P17"), "people": amount("P1082", "psv"), "area": amount("P2046"), "height": amount("P2044"),
                   "length": amount("P2043"), "continent": links("P30"), "borders": links("P47")},
    }
    OUT.mkdir(parents=True, exist_ok=True)
    for kind, parts in kinds.items():
        fame = {}
        for part in parts:
            for p, n in lists[part].items():
                fame[p] = max(n, fame.get(p, 0))
        ids = sorted(fame, key=lambda p: (-fame[p], p))
        text = f"SELECT ?p ?l ?d WHERE {{ %IDS% {LABEL % {'x': '?p', 'n': 'l'}} {DESCRIBED % {'x': '?p', 'n': 'd'}} }}"
        names = {r["p"]: r for r in details(f"{kind}.names", ids, text)}
        also = {}
        for r in details(f"{kind}.also", ids, 'SELECT ?p ?a WHERE { %IDS% ?p skos:altLabel|rdfs:label ?a FILTER(lang(?a) IN ("zh", "zh-cn", "zh-hans", "zh-tw", "zh-hk")) }'):
            also.setdefault(r["p"], []).append(simple(r["a"]))
        table = {}
        for column, query in columns[kind].items():
            for r in details(f"{kind}.{column}", ids, query):
                table.setdefault((r["p"], column), []).append(r)
        lines = []
        for p in ids:
            # 「第七天 (小说)」 is called 第七天.
            label = re.sub(r" ?[(（][^()（）]*[)）]$", "", simple(names.get(p, {}).get("l", "")))
            if (kind == "places" and p in SKIPPED) or not label or (kind != "works" and not re.search(r"[\u4e00-\u9fff]", label)):
                continue
            cells = [label, "/".join(sorted({a for a in also.get(p, []) if a != label and len(a) > 1})[:12]), simple(names[p].get("d", ""))]
            for column, query in columns[kind].items():
                rows = table.get((p, column), [])
                if "timeValue" in query:
                    found = sorted(filter(None, map(when, rows)), key=lambda d: (-d.count("-"), d))
                    cells.append(found[0] if found else "")
                elif "quantityAmount" in query:
                    latest = max(rows, key=lambda r: r.get("t", ""), default=None)
                    year = (latest or {}).get("t", "")[:4]
                    value = f"{float(latest['v']):.10g}" if latest else ""
                    cells.append(value + ("@" + year if column == "people" and value and year else ""))
                else:
                    rows.sort(key=lambda r: -int(r.get("m", 0)))
                    cells.append("/".join(dict.fromkeys(simple(r["v"]) for r in rows[:16 if column == "borders" else 4])))
            if kind == "places":
                cells.insert(0, next(part[:-1] if part != "cities" and part != "countries" else {"cities": "city", "countries": "country"}[part]
                                     for part in parts if p in lists[part]))
            if any(cells[2:]):
                lines.append("|".join(cells))
        today = datetime.date.today().isoformat()
        head = {"people": "", "works": "", "places": "种类|"}[kind] + "名字|别名(/分隔)|说明|" + "|".join(columns[kind])
        (OUT / f"{kind}.txt").write_text(
            f"# Wikidata, CC0, {today}, by tools/wikidata.py. The best known first.\n# {head}\n" + "\n".join(lines) + "\n", encoding="utf-8")
        print(kind, len(lines), "lines")


if __name__ == "__main__":
    main()
