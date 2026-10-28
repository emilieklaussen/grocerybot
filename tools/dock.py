import json, sys
from collections import Counter
for f in sys.argv[1:]:
    rows = [json.loads(l) for l in open(f)]
    waits = []; prehold = []
    nt = len(rows[0]["trucks"])
    start = {}
    for s in rows:
        held = Counter(i for b in s["bots"] for i in b["inventory"])
        for t in s["trucks"]:
            if t["state"] == "docked" and t["id"] not in start:
                start[t["id"]] = s["round"]
                need = Counter(t["order"]["items_required"]) - Counter(t["order"]["items_delivered"])
                prehold.append(sum(min(held[k], v) for k, v in need.items()) / max(1, sum(need.values())))
            if t["state"] == "leaving" and t["id"] in start:
                waits.append(s["round"] - start.pop(t["id"]))
    if waits:
        waits.sort()
        print(f.split("/")[-1], "orders", len(waits), "dock->done median", waits[len(waits)//2], "mean %.1f" % (sum(waits)/len(waits)), "items already carried at docking %.0f%%" % (100*sum(prehold)/len(prehold)))
