"""For each recorded game: final score and the longest stretch with no bot moving or score change."""
import glob, json, sys
for f in sorted(glob.glob(sys.argv[1] + "/*.jsonl")):
    rows = [json.loads(l) for l in open(f)]
    best = (0, 0); start = 0
    for i in range(1, len(rows)):
        a, b = rows[i-1], rows[i]
        moved = any(x["position"] != y["position"] or x["inventory"] != y["inventory"] for x, y in zip(a["bots"], b["bots"]))
        if moved:
            start = i
        elif i - start > best[0]:
            best = (i - start, start)
    print(f.split("/")[-1], "score", rows[-1]["score"], "rounds", len(rows), "longest freeze", best[0], "from round", best[1])
