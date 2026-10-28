import json, sys, glob
from collections import Counter
for f in sys.argv[1:]:
    rows = [json.loads(l) for l in open(f)]
    st = Counter(); idle = 0; full = 0; empty_bots = 0
    dock_wait = []
    for s in rows:
        for t in s["trucks"]:
            st[t["state"]] += 1
        for b in s["bots"]:
            empty_bots += not b["inventory"]
            full += len(b["inventory"]) == 3
    n = len(rows); nb = len(rows[0]["bots"]); nt = len(rows[0]["trucks"])
    moved = sum(1 for i in range(1, n) for x, y in zip(rows[i-1]["bots"], rows[i]["bots"]) if x["position"] != y["position"])
    print(f.split("/")[-1], "score", rows[-1]["score"], "orders", rows[-1]["orders_completed"],
          "truck-state%", {k: round(100*v/(n*nt)) for k, v in st.items()},
          "empty-bot%", round(100*empty_bots/(n*nb)), "full%", round(100*full/(n*nb)), "moving%", round(100*moved/(n*nb)))
