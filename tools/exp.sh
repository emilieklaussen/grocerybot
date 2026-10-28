#!/bin/sh
# usage: tools/exp.sh NAME [SEEDS] [STORES]  (env vars pass through to the bot)
# Runs the simulator and compares against results/base.jsonl.
cd "$(dirname "$0")/.."
mkdir -p results
python3 tools/sim.py run --seeds ${2:-1-50} --store ${3:-all} --jobs 4 --json > results/$1.jsonl 2>/dev/null
python3 tools/compare.py results/base.jsonl results/$1.jsonl
