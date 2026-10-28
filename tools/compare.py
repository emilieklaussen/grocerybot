"""Paired comparison of two `sim.py run --json` outputs (same stores and seeds).

  python3 tools/compare.py base.jsonl new.jsonl
Per store: mean of each, mean paired difference and its ±95% interval.
"""
import json
import statistics as S
import sys
from collections import defaultdict


def load(path):
    out = defaultdict(dict)
    for line in open(path):
        if line.startswith("{"):
            r = json.loads(line)
            out[r["store"]][r["seed"]] = r["score"]
    return out


a, b = load(sys.argv[1]), load(sys.argv[2])
total = 0.0
for st in ["easy", "medium", "hard", "expert", "nightmare"]:
    seeds = sorted(set(a[st]) & set(b[st]))
    if not seeds:
        continue
    d = [b[st][s] - a[st][s] for s in seeds]
    m = S.mean(d)
    ci = 2 * S.stdev(d) / len(d) ** 0.5 if len(d) > 1 else 0
    total += m
    flag = "better" if m - ci > 0 else ("WORSE" if m + ci < 0 else "")
    print(f"{st:10s} n={len(d):3d} base {S.mean(a[st][s] for s in seeds):6.1f} new {S.mean(b[st][s] for s in seeds):6.1f}"
          f"  diff {m:+6.1f} ±{ci:4.1f} {flag}")
print(f"sum of diffs {total:+.1f}")
