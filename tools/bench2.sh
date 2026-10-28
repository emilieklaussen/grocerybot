#!/bin/sh
# Runs standard-v1 and evaluation-v1 in parallel (6 games per store); prints per-store means.
# usage: bench2.sh [bot.py path]
BOT=${1:-/home/user/my-bot/bot.py}
D=$(mktemp -d)
cd /home/user/my-bot
for s in standard-v1 evaluation-v1; do
  $HOME/.local/bin/grocerybot --json benchmark --suite $s -- python3 -u $BOT > $D/$s.json 2>/dev/null &
done
wait
cat $D/*.json | python3 -c '
import json, sys
from collections import defaultdict
tot = defaultdict(list)
for line in sys.stdin:
    line = line.strip()
    if not line.startswith("{"): continue
    for c in json.loads(line)["data"]["cases"]:
        tot[c["store"]].append(c["score"] if not c["failure"] else 0)
s = 0
for k in ["easy","medium","hard","expert","nightmare"]:
    v = tot[k]; m = sum(v)/len(v); s += m
    print(f"{k:10s} n={len(v)} mean={m:7.1f} min={min(v):4d}  {v}")
print(f"SUM of means {s:.1f}")
'
rm -rf $D
