"""Per-order timeline from a recorded replay: reveal, dock, done; last unit's pick/assign timing."""
import json, sys, statistics as st
R = json.load(open(sys.argv[1]))[sys.argv[2] if len(sys.argv) > 2 else "nightmare"]
F = R["frames"]; nb = len(F[0]["b"]); nt = len(F[0]["t"])
held = [[] for _ in range(nb)]  # list of (type, pick round)
orders = []  # per truck current
cur = [None] * nt
for r in range(len(F) - 1):
    a, b = F[r], F[r + 1]
    for t in range(nt):
        sa, sb = a["t"][t], b["t"][t]
        if cur[t] is None:
            cur[t] = {"truck": t, "reveal": 0, "dock": 0 if sb[0] == "d" else None, "units": []}
        if sa[0] == "l" and sb[0] == "a":
            cur[t] = {"truck": t, "reveal": r + 1, "dock": None, "units": [], "n": len(sb[2])}
        if sb[0] == "d" and cur[t]["dock"] is None:
            cur[t]["dock"] = r + 1
        if sa[0] == "d" and sb[0] == "l":
            cur[t]["done"] = r + 1
            orders.append(cur[t])
    for k in range(nb):
        ia, ib = list(a["b"][k][2]), list(b["b"][k][2])
        # gains
        tmp = list(ia)
        for x in ib:
            if x in tmp: tmp.remove(x)
            else: held[k].append((x, r))
        # losses = loads
        tmp = list(ib)
        lost = []
        for x in ia:
            if x in tmp: tmp.remove(x)
            else: lost.append(x)
        if lost:
            x0, y0 = a["b"][k][0], a["b"][k][1]
            tt = next(t for t in range(nt) if [x0, y0] in R["trucks"][t]["cells"])
            for x in lost:
                j = next(j for j, h in enumerate(held[k]) if h[0] == x)
                _, pr = held[k].pop(j)
                cur[tt]["units"].append((pr, r, k))
os_ = [o for o in orders if o["reveal"] > 30 and o["dock"] is not None]
def m(f): return round(st.mean(f(o) for o in os_), 1)
print("orders", len(os_))
print("reveal->dock", m(lambda o: o["dock"] - o["reveal"]), " dock->done", m(lambda o: o["done"] - o["dock"]))
print("last unit: pick - reveal", m(lambda o: max(o["units"], key=lambda u: u[1])[0] - o["reveal"]),
      " load - pick", m(lambda o: max(o["units"], key=lambda u: u[1])[1] - max(o["units"], key=lambda u: u[1])[0]))
print("first unit load - reveal", m(lambda o: min(u[1] for u in o["units"]) - o["reveal"]))
print("units picked before reveal (stock)", sum(1 for o in os_ for u in o["units"] if u[0] < o["reveal"]), "of", sum(len(o["units"]) for o in os_))
print("mean load-pick all units", m(lambda o: st.mean(u[1] - u[0] for u in o["units"])))
print("distinct bots per order", m(lambda o: len({u[2] for u in o["units"]})))
# per-order: rounds after dock until each unit loaded, sorted
import collections
lat = collections.Counter()
for o in os_:
    for u in o["units"]:
        lat[min(40, max(-1, (u[1] - o["dock"]) // 5 * 5))] += 1
print("unit load time rel. dock (5-round bins)", sorted(lat.items()))
# what does the last carrier do between pick and load?
acts = collections.Counter(); loads_other = []; waits = []; dist_dock = []
for o in os_:
    pr, lr, k = max(o["units"], key=lambda u: u[1])
    c = collections.Counter(F[r]["b"][k][3] for r in range(pr + 1, lr))
    acts.update(c)
    nl = sum(1 for r in range(pr + 1, lr) if F[r]["b"][k][3] == "L")
    loads_other.append(nl)
    # stationary rounds (position unchanged)
    waits.append(sum(1 for r in range(pr + 1, lr) if F[r]["b"][k][:2] == F[r + 1]["b"][k][:2] and F[r]["b"][k][3] not in "pL"))
tot = sum(acts.values())
print("last carrier actions between pick and load:", {a: round(v / len(os_), 1) for a, v in acts.most_common()})
print("loads at other trucks", round(st.mean(loads_other), 2), " no-progress rounds", round(st.mean(waits), 1))
from collections import deque
blocked = {tuple(w) for w in R["walls"]} | {(i[0], i[1]) for i in R["items"]}
W, H = R["w"], R["h"]
def bfs(srcs):
    d = {tuple(s): 0 for s in srcs}; q = deque(d)
    while q:
        c = q.popleft()
        for dx, dy in ((1,0),(-1,0),(0,1),(0,-1)):
            n = (c[0]+dx, c[1]+dy)
            if 0 <= n[0] < W and 0 <= n[1] < H and n not in blocked and n not in d:
                d[n] = d[c] + 1; q.append(n)
    return d
DT = [bfs(t["cells"]) for t in R["trucks"]]
ex = 0
for o in os_[:12]:
    pr, lr, k = max(o["units"], key=lambda u: u[1])
    t = o["truck"]
    tr = [DT[t][tuple(F[r]["b"][k][:2])] for r in range(pr, lr + 1, 2)]
    print("T%d rev %d dock %d pick %d load %d | dist every 2r:" % (t, o["reveal"], o["dock"], pr, lr), tr)
# decomposition for the last unit of each order relative to dock time
pre = post_pick = post_load = held_at_dock = 0
ph = []
for o in os_:
    pr, lr, k = max(o["units"], key=lambda u: u[1])
    if pr < o["dock"]: held_at_dock += 1
    ph.append((max(0, pr - o["dock"]), lr - max(pr, o["dock"])))
print("last unit held at dock: %d of %d; mean rounds after dock until pick %.1f, then until load %.1f" % (held_at_dock, len(os_), st.mean(a for a, b in ph), st.mean(b for a, b in ph)))
oth_loads = []; oth_picks = []; dist0 = []; waits = []
for o in os_:
    pr, lr, k = max(o["units"], key=lambda u: u[1])
    s = max(pr, o["dock"])
    oth_loads.append(sum(1 for r in range(s, lr) if F[r]["b"][k][3] == "L"))
    oth_picks.append(sum(1 for r in range(s, lr) if F[r]["b"][k][3] == "p"))
    waits.append(sum(1 for r in range(s, lr) if F[r]["b"][k][:2] == F[r + 1]["b"][k][:2] and F[r]["b"][k][3] not in "pL"))
    dist0.append(DT[o["truck"]][tuple(F[s]["b"][k][:2])])
print("after dock: last carrier dist %.1f, other loads %.2f, picks %.2f, still %.1f, rounds %.1f" % (st.mean(dist0), st.mean(oth_loads), st.mean(oth_picks), st.mean(waits), st.mean(b for a, b in ph)))
print("share with other loads first: %.0f%%" % (100 * sum(1 for x in oth_loads if x) / len(oth_loads)))
