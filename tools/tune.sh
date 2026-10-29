#!/bin/sh
# usage: tools/tune.sh NAME SEEDS STORES "VAR=val VAR=val"  -> paired diff vs results/ref.jsonl
cd "$(dirname "$0")/.."
env $4 python3 tools/sim.py run --seeds $2 --store $3 --jobs 4 --json > results/$1.jsonl 2>/dev/null
python3 tools/compare.py results/ref.jsonl results/$1.jsonl | grep -v "^sum"
