import json, sys, collections, statistics as st
R = json.load(open(sys.argv[1]))[sys.argv[2] if len(sys.argv) > 2 else "nightmare"]
F = R["frames"]; nb = len(F[0]["b"])
cells = {tuple(c): t for t, tr in enumerate(R["trucks"]) for c in tr["cells"]}
onrow = []; visits = []; cur = {}
cat = collections.Counter()
for r in range(len(F) - 1):
    n = 0
    for k in range(nb):
        x, y, inv, a = F[r]["b"][k]
        if y == 1:
            n += 1
            moved = F[r + 1]["b"][k][:2] != [x, y]
            tst = None
            if (x, y) in cells:
                tst = F[r]["t"][cells[(x, y)]][0]
            if a == "L":
                c = "load_ok" if len(F[r + 1]["b"][k][2]) < len(inv) else "load_fail"
            elif moved:
                c = "move"
            elif a in "udlr":
                c = "blocked"
            else:
                c = "wait_docked" if tst == "d" else "wait_trucknotdocked" if tst else "wait_offcell"
            cat[c + ("" if inv else "_empty")] += 1
            if k not in cur:
                cur[k] = [r, 0]
            if a == "L": cur[k][1] += 1
        elif k in cur:
            s, l = cur.pop(k); visits.append((r - s, l))
    onrow.append(n)
print("bots on row1 mean", round(st.mean(onrow), 2), "max", max(onrow))
print("visits", len(visits), "mean len", round(st.mean(v[0] for v in visits), 1), "loads/visit", round(st.mean(v[1] for v in visits), 2))
tot = sum(cat.values())
for c, v in cat.most_common(): print(c, v, round(100 * v / tot, 1))
