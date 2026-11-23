import json, collections, sys
from collections import deque
for name in sys.argv[2:]:
    R = json.load(open(sys.argv[1]))[name]; F = R["frames"]; nb = len(F[0]["b"]); W, H = R["w"], R["h"]
    blocked = {tuple(w) for w in R["walls"]} | {(i[0], i[1]) for i in R["items"]}
    load = {tuple(c): t for t, tr in enumerate(R["trucks"]) for c in tr["cells"]}
    cache = {}
    def bfs(s):
        if s in cache: return cache[s]
        d = {s: 0}; q = deque([s])
        while q:
            c = q.popleft()
            for dx, dy in ((1,0),(-1,0),(0,1),(0,-1)):
                n = (c[0]+dx, c[1]+dy)
                if 0 <= n[0] < W and 0 <= n[1] < H and n not in blocked and n not in d:
                    d[n] = d[c] + 1; q.append(n)
        cache[s] = d; return d
    tot = collections.Counter(); zone = collections.Counter()
    for k in range(nb):
        for r in range(len(F) - 1):
            x, y, inv, a = F[r]["b"][k]
            if a != "L" or (x, y) not in load: continue
            t = load[(x, y)]
            # walk back to find when the truck was docked and the bot already held its final cargo (no picks since)
            r0 = r
            while r0 > 0 and F[r0 - 1]["b"][k][3] not in "pL" and F[r0 - 1]["t"][t][0] == "d":
                r0 -= 1
            if r0 == r or F[r0]["t"][t][0] != "d": continue
            s = tuple(F[r0]["b"][k][:2]); d = bfs(s)[(x, y)]
            used = r - r0
            tot["legs"] += 1; tot["bfs"] += d; tot["rounds"] += used
            for rr in range(r0, r):
                p = tuple(F[rr]["b"][k][:2]); q = tuple(F[rr + 1]["b"][k][:2])
                if bfs(q).get((x, y), 99) >= bfs(p).get((x, y), 99):  # no progress this round
                    zone["row1" if p[1] == 1 else "aisleU" if p[1] < 9 else "cross" if p[1] == 9 else "low"] += 1
    n = tot["legs"]
    print(name, R["score"], "urgent legs", n, "bfs %.1f rounds %.1f lost %.1f" % (tot["bfs"] / n, tot["rounds"] / n, (tot["rounds"] - tot["bfs"]) / n), "lost rounds by zone", dict(zone))
