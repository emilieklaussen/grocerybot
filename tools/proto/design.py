"""Search a one-way street plan for the Nightmare store (hill climbing over segment directions).

Segments: each aisle column in the upper block (between row 1 and the cross row) and in the lower block
(between the cross row and the bottom lane), and each piece of the three corridor rows (bay row, cross row,
bottom lane) between consecutive aisle junctions. Lane changes inside 2-wide aisles and the parking row are
two-way. Objective: mean over shelf-access cells a and trucks t of d(t -> a) + d(a -> t) (a round trip from
a truck to an item and back), with every cell strongly connected.
Writes design.json: {"seg": {key: +1/-1}}.
"""
import json
import random
import sys
from collections import deque

sys.path.insert(0, "/home/user/grocerybot/tools")
import sim  # noqa: E402

L = sim.load_layout("nightmare")
g = L["grid"]
W, H = g["width"], g["height"]
blocked = {tuple(w) for w in g["walls"]} | {tuple(i["position"]) for i in L["items"]}
cells = [(x, y) for y in range(H) for x in range(W) if (x, y) not in blocked]
ix = {c: k for k, c in enumerate(cells)}
ROWS = sorted({y for y in range(H) if all((x, y) in ix for x in range(1, W - 1))})  # fully open rows
BAY = 1
PARK = H - 2  # the last open row: two-way parking
LANES = [y for y in ROWS if y != PARK]  # bay row, cross row, bottom lane
AX = sorted({x for (x, y) in cells if y == 2})  # aisle columns (open below the bay row)


def seg_of(a, b):
    """Segment key and orientation sign for the move a->b, or None for a two-way edge."""
    (x0, y0), (x1, y1) = a, b
    if y0 == y1:
        if y0 in LANES:
            xs = [x for x in AX]
            k = sum(1 for x in xs if x <= min(x0, x1))
            return ("r%d_%d" % (y0, k), 1 if x1 > x0 else -1)
        return None  # lane change inside a wide aisle or parking row
    if min(y0, y1) >= PARK - 1:
        return None  # parking row <-> bottom lane
    lo, hi = min(y0, y1), max(y0, y1)
    upper = hi <= ROWS[1]
    return ("%s%d" % ("u" if upper else "l", x0), 1 if y1 > y0 else -1)


edges = []
for c in cells:
    x, y = c
    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
        n = (x + dx, y + dy)
        if n in ix:
            edges.append((ix[c], ix[n], seg_of(c, n)))
keys = sorted({e[2][0] for e in edges if e[2]})
acc = sorted({ix[(x + dx, y + dy)] for it in L["items"] for (x, y) in [tuple(it["position"])] for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)) if (x + dx, y + dy) in ix})
loads = [[ix[tuple(c)] for c in t["load_cells"]] for t in L["trucks"]]
N = len(cells)


def graph(seg):
    fw = [[] for _ in range(N)]
    bw = [[] for _ in range(N)]
    for u, v, s in edges:
        if s is None or seg[s[0]] == s[1]:
            fw[u].append(v)
            bw[v].append(u)
    return fw, bw


def bfs(adj, srcs):
    d = [10 ** 6] * N
    q = deque()
    for s in srcs:
        d[s] = 0
        q.append(s)
    while q:
        u = q.popleft()
        for v in adj[u]:
            if d[v] > d[u] + 1:
                d[v] = d[u] + 1
                q.append(v)
    return d


def cost(seg):
    fw, bw = graph(seg)
    if max(bfs(fw, [0])) >= 10 ** 6 or max(bfs(bw, [0])) >= 10 ** 6:
        return 1e9
    tot = 0.0
    for lc in loads:
        to_t = bfs(bw, lc)    # a -> truck
        from_t = bfs(fw, lc)  # truck -> a
        tot += sum(to_t[a] + from_t[a] for a in acc)
    return tot / (len(acc) * len(loads))


def two_way():
    fw = [[] for _ in range(N)]
    for u, v, s in edges:
        fw[u].append(v)
    tot = 0.0
    for lc in loads:
        d = bfs(fw, lc)
        tot += sum(2 * d[a] for a in acc)
    return tot / (len(acc) * len(loads))


if __name__ == "__main__":
    rnd = random.Random(int(sys.argv[1]) if len(sys.argv) > 1 else 1)
    print("segments", len(keys), "two-way round trip %.2f" % two_way())
    best = None
    for restart in range(int(sys.argv[2]) if len(sys.argv) > 2 else 6):
        seg = {k: rnd.choice((1, -1)) for k in keys}
        c = cost(seg)
        tries = 0
        while c >= 1e9 and tries < 200:
            seg = {k: rnd.choice((1, -1)) for k in keys}
            c = cost(seg)
            tries += 1
        improved = True
        while improved:
            improved = False
            order = keys[:]
            rnd.shuffle(order)
            for k in order:
                seg[k] = -seg[k]
                c2 = cost(seg)
                if c2 < c - 1e-9:
                    c = c2
                    improved = True
                else:
                    seg[k] = -seg[k]
        print("restart", restart, "round trip %.2f" % c, flush=True)
        if best is None or c < best[0]:
            best = (c, dict(seg))
    json.dump({"seg": best[1], "cost": best[0]}, open("design.json", "w"))
    print("best %.2f" % best[0])
