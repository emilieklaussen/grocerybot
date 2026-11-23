import json, collections, sys
from collections import deque
for name in sys.argv[2:]:
    R = json.load(open(sys.argv[1]))[name]; F = R["frames"]; nb = len(F[0]["b"]); W, H = R["w"], R["h"]
    blocked = {tuple(w) for w in R["walls"]} | {(i[0], i[1]) for i in R["items"]}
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
    agg = collections.defaultdict(lambda: [0, 0, 0, 0])  # legs, bfs, moves, still
    for k in range(nb):
        start = None; mv = st = 0; loaded = False
        for r in range(len(F) - 1):
            x, y, inv, a = F[r]["b"][k]
            if a in "pL":
                if start is not None:
                    typ = ("loaded" if loaded else "empty") + "->" + ("pick" if a == "p" else "load")
                    g = agg[typ]; g[0] += 1; g[1] += bfs(start)[(x, y)]; g[2] += mv; g[3] += st
                start = (x, y); mv = st = 0; loaded = bool(F[r + 1]["b"][k][2])
            else:
                if F[r + 1]["b"][k][:2] != [x, y]: mv += 1
                elif start is not None: st += 1
    print(name, R["score"])
    for t, (n, b, m, s) in sorted(agg.items()):
        print("  %-14s legs %4d  bfs %5.1f  moves %5.1f  still %5.1f  excess %4.1f" % (t, n, b / n, m / n, s / n, (m - b) / n))
