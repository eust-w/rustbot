"""Score the bot on SmolTalkBench: an LLM judge compares each reply with the reference.

    python3 tools/winrate.py GOLD.json REPLIES.tsv PROMPT.txt OUT.jsonl --url URL --model MODEL
        [--key-env NAME] [--limit N] [--jobs N] [--mock]

GOLD.json is the benchmark's rows, REPLIES.tsv the output of the `trace` example on their
instructions (one conversation each), PROMPT.txt AlpacaEval's `alpaca_eval_clf.txt`. The method is the
one on the benchmark's card: DeepSeek-V4.1-Flash, AlpacaEval 2.0's weighted annotator (the judge's
probability for the reply, from its top 5 log-probabilities, in an order fixed by the prompt), and a
reply over 500 characters longer than its reference counts as a tie at most.

URL is the base of an OpenAI-style API ("https://host/v1") whose chat completions return log-probabilities;
the key is read from the environment variable NAME (JUDGE_API_KEY). It costs money, unless --mock, which
makes up the judge's answers. Judgements are appended to OUT.jsonl, and a run picks up where the last one
stopped, so give each judge its own file.
"""
import argparse
import ast
import concurrent.futures
import json
import math
import os
import random
import sys
import time
import urllib.error
import urllib.request


def messages(prompt, instruction, first, second):
    out = []
    for part in prompt.split("<|im_start|>")[1:]:
        role, text = part.split("\n", 1)
        text = text.split("<|im_end|>", 1)[0].strip()
        for name, value in (("{instruction}", instruction), ("{output_1}", first), ("{output_2}", second)):
            head, found, tail = text.partition(name)
            text = head + "\0" + name + tail if found else text
        for name, value in (("{instruction}", instruction), ("{output_1}", first), ("{output_2}", second)):
            text = text.replace("\0" + name, value)
        out.append({"role": role.strip(), "content": text})
    return out


def ask(chat, args):
    """(the judge's log-probability for each token, the model that answered)."""
    if args.mock:
        p = random.Random(chat[-1]["content"]).random()
        return {"m": math.log(p), "M": math.log(1 - p)}, "mock"
    # At temperature 0 some servers report the chosen token as certain; 1 leaves the probabilities as they are.
    body = {"model": args.model, "messages": chat, "max_tokens": 1, "temperature": 1, "logprobs": True,
            "top_logprobs": 5, "thinking": {"type": "disabled"}}
    request = urllib.request.Request(args.url.rstrip("/") + "/chat/completions", json.dumps(body).encode(), {
        "Authorization": "Bearer " + os.environ[args.key_env], "Content-Type": "application/json",
        "User-Agent": "winrate/1"})
    for attempt in range(6):
        try:
            with urllib.request.urlopen(request, timeout=60) as r:
                got = json.load(r)
            top = got["choices"][0]["logprobs"]["content"][0]["top_logprobs"]
            found = {t["token"]: t["logprob"] for t in top}
            if "m" in found or "M" in found:
                return found, got.get("model")
            problem = "no m or M in %r" % found
        except urllib.error.HTTPError as e:
            problem = "HTTP %d %s" % (e.code, e.read()[:200])
            if e.code in (400, 401, 402, 403, 404):
                sys.exit(problem)
        except (OSError, KeyError, IndexError, TypeError, ValueError) as e:
            problem = repr(e)
        time.sleep(2 ** attempt)
    return None, problem


def main():
    ap = argparse.ArgumentParser()
    for name in ("gold", "replies", "prompt", "out"):
        ap.add_argument(name)
    ap.add_argument("--url")
    ap.add_argument("--model")
    ap.add_argument("--key-env", default="JUDGE_API_KEY")
    ap.add_argument("--limit", type=int)
    ap.add_argument("--jobs", type=int, default=16)
    ap.add_argument("--mock", action="store_true")
    args = ap.parse_args()
    if not args.mock and not (args.url and args.model and os.environ.get(args.key_env)):
        ap.error("needs --url, --model and a key in %s" % args.key_env)
    gold = json.load(open(args.gold, encoding="utf-8"))
    with open(args.replies, encoding="utf-8", newline="\n") as f:
        replies = [ast.literal_eval(line.split("\t", 1)[0]) for line in f.read().split("\n")[:-1]]
    if len(replies) != len(gold):
        sys.exit("%d replies for %d prompts" % (len(replies), len(gold)))
    prompt = open(args.prompt, encoding="utf-8").read()
    # The command line shows a reply as one line.
    rows = [(g, " ".join(r.split())) for g, r in zip(gold, replies)][:args.limit]
    done = {}
    if os.path.exists(args.out):
        for line in open(args.out, encoding="utf-8"):
            one = json.loads(line)
            done[one["id"], one["reply"]] = one

    def judge(row):
        g, reply = row
        if (g["id"], reply) in done:
            return done[g["id"], reply]
        # AlpacaEval's order: the reference comes first unless this says to switch.
        switch = random.Random("is_switched_outputs" + g["instruction"] + "0").choices([False, True], k=1)[0]
        pair = (reply, g["output"]) if switch else (g["output"], reply)
        found, by = ask(messages(prompt, g["instruction"], *pair), args)
        if found is None:
            print("no judgement for %s: %s" % (g["id"], by), file=sys.stderr)
            return None
        first = math.exp(found.get("m", -math.inf))
        first /= first + math.exp(found.get("M", -math.inf))
        return {"id": g["id"], "reply": reply, "score": first if switch else 1 - first, "first": switch, "by": by}

    with concurrent.futures.ThreadPoolExecutor(args.jobs) as pool, open(args.out, "a", encoding="utf-8") as out:
        scored = []
        for row, one in zip(rows, pool.map(judge, rows)):
            if one is None:
                continue
            if (one["id"], one["reply"]) not in done:
                out.write(json.dumps(one, ensure_ascii=False) + "\n")
            long = len(one["reply"]) > len(row[0]["output"]) + 500
            scored.append((row[0]["group"], one["score"], min(one["score"], 0.5) if long else one["score"]))

    def report(name, some):
        n = len(some)
        mean = sum(s[2] for s in some) / n
        error = math.sqrt(sum((s[2] - mean) ** 2 for s in some) / max(1, n - 1) / n)
        print("%-9s %4d prompts  win rate %.1f%% +- %.1f  (without the length penalty %.1f%%)"
              % (name, n, 100 * mean, 100 * error, 100 * sum(s[1] for s in some) / n))
    for group in sorted({s[0] for s in scored}):
        report(group, [s for s in scored if s[0] == group])
    report("all", scored)
    print("judged %d of %d" % (len(scored), len(rows)))


if __name__ == "__main__":
    main()
