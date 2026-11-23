"""tours.py generalised to order ids, so tasks can target a truck's NEXT order when the simulator shows it
(SIM_PEEK=1, offline experiment only). Without P_PEEK it behaves like tours.py.
Env: P_LATE_W, P_MARGIN, P_PEEK, P_STAY (assumed stay before the next order's trip), P_STATS.
"""
import itertools
import json
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from stock import Map, DIRS  # noqa: E402
from collections import deque

UP_U = {1, 9, 13, 18, 22, 27}      # upper-block aisles that run up (towards the bay row)
UP_L = {5, 14, 23, 28}             # lower-block aisles that run up (towards the cross row)
ONEWAY = int(os.environ.get("P_ONEWAY", "1"))
STUCK = int(os.environ.get("P_STUCK", "3"))


DESIGN = None
if os.environ.get("P_DESIGN"):
    import design as _D
    DESIGN = json.load(open(os.environ["P_DESIGN"]))["seg"]


def allowed(a, b):
    """Directed move a->b in the one-way street plan (cells are (x, y))."""
    if not ONEWAY:
        return True
    if DESIGN is not None:
        sg = _D.seg_of(a, b)
        return sg is None or DESIGN[sg[0]] == sg[1]
    (x0, y0), (x1, y1) = a, b
    ymax = M.h - 2
    if y0 == y1:  # lateral
        if y0 == 1:
            return x1 > x0
        if y0 == 9:
            return x1 < x0
        if y0 == ymax - 1:
            return x1 > x0
        if y0 == ymax:
            return True
        return True  # lane change inside a 2-wide aisle
    up = y1 < y0
    if y0 >= ymax - 1 and y1 >= ymax - 1:
        return True  # between the two bottom rows
    xa = x0
    if 1 <= min(y0, y1) and max(y0, y1) <= 9:   # upper block incl. joins to rows 1 and 9
        return up == (xa in UP_U)
    return up == (xa in UP_L)                    # lower block incl. joins to rows 9 and 15


def directed(Mp):
    n = len(Mp.cells)
    Mp.dnb = [[v for v in Mp.nb[u] if allowed(Mp.cells[u], Mp.cells[v])] for u in range(n)]
    rev = [[] for _ in range(n)]
    for u in range(n):
        for v in Mp.dnb[u]:
            rev[v].append(u)
    # d[a][b] = directed distance a -> b; compute by reverse BFS from every target b
    D = [[10 ** 6] * n for _ in range(n)]
    for b in range(n):
        D[b][b] = 0
        q = deque([b])
        while q:
            v = q.popleft()
            for u in rev[v]:
                if D[u][b] > D[v][b] + 1:
                    D[u][b] = D[v][b] + 1
                    q.append(u)
    Mp.d = D

LATE_W = float(os.environ.get("P_LATE_W", "0.1"))
MARGIN = int(os.environ.get("P_MARGIN", "1"))
PEEK = int(os.environ.get("P_PEEK", "0"))
STAY = float(os.environ.get("P_STAY", "3"))
TRIP = float(os.environ.get("P_TRIP", "22"))
STATS = Counter()
STUCKC = Counter()
SPAWN = None
OT = {}
M = None
task = {}  # bot -> [order id, [types still to pick]]
PARK = os.environ.get("P_PARK", "mid")
PARKS = None


def park_cells(nb):
    """k-center spread of parking cells over access cells (each idle bot near some shelf cluster)."""
    acc = sorted({c for v in M.access.values() for _, c in v})
    cand = [c for c in range(len(M.cells)) if c not in M.row]
    if PARK == "bottom":
        ys = max(M.cells[c][1] for c in cand)
        return [c for c in cand if M.cells[c][1] >= ys - 1]
    if PARK != "kc":
        return M.park
    chosen = [min(cand, key=lambda c: sum(M.d[c][a] for a in acc))]
    while len(chosen) < nb:
        far = max(acc, key=lambda a: min(M.d[a][c] for c in chosen))
        chosen.append(min(cand, key=lambda c: M.d[c][far]))
    return chosen


def tour(p, types, t):
    best = None
    for perm in set(itertools.permutations(types)):
        c, mv, seq = p, 0, []
        for ty in perm:
            nc = min((cc for _, cc in M.access[ty]), key=lambda cc: M.d[c][cc])
            mv += M.d[c][nc]
            c = nc
            seq.append(ty)
        mv += M.dload(c, t)
        if best is None or mv < best[0]:
            best = (mv, seq)
    return best


def decide(s):
    global M
    if M is None:
        M = Map(s)
        M.h = s["grid"]["height"]
        directed(M)
        M.nb = M.dnb
        if ONEWAY:
            M.park = [c for c in range(len(M.cells)) if M.cells[c][1] == M.h - 2]
        bad = sum(1 for a in range(len(M.cells)) for b in range(len(M.cells)) if M.d[a][b] >= 10 ** 6)
        if bad:
            sys.stderr.write("unreachable pairs %d\n" % bad)
    global SPAWN
    bots = s["bots"]
    nb = len(bots)
    if SPAWN is None:
        SPAWN = M.ix[tuple(bots[0]["position"])]
    pos = [M.ix[tuple(b["position"])] for b in bots]
    inv = [list(b["inventory"]) for b in bots]
    trucks = s["trucks"]
    rnd = s["round"]
    # orders: id -> (truck, deadline, remaining Counter, current?)
    orders = {}
    for t, tr in enumerate(trucks):
        o = tr.get("order")
        cur_rem = Counter()
        if o and tr["state"] != "leaving":
            cur_rem = Counter(o["items_required"]) - Counter(o["items_delivered"])
            if cur_rem:
                orders[o["id"]] = (t, tr["rounds_until_back"], cur_rem, True)
        if PEEK and tr.get("next_order"):
            no = tr["next_order"]
            if tr["state"] == "leaving" or not cur_rem:
                dl = tr["rounds_until_back"] + TRIP  # current order done; next shows after this trip
            else:
                dl = tr["rounds_until_back"] + STAY + TRIP
            orders[no["id"]] = (t, dl, Counter(no["items_required"]), False)
    for b in list(task):
        oid, picks = task[b]
        if oid not in orders:
            del task[b]
            continue
        t, dl, rem, cur = orders[oid]
        if not picks and not (Counter(inv[b]) & rem):
            del task[b]
    claim = {oid: Counter() for oid in orders}
    for b, (oid, picks) in task.items():
        claim[oid] += (Counter(inv[b]) & orders[oid][2])
    for b, (oid, picks) in task.items():
        rem = orders[oid][2]
        for ty in list(picks):
            if claim[oid][ty] >= rem[ty]:
                picks.remove(ty)
            else:
                claim[oid][ty] += 1
    for oid in sorted(orders, key=lambda o: orders[o][1]):
        t, rub, rem, cur = orders[oid]
        un = list((rem - claim[oid]).elements())
        while un:
            best = None
            for b in range(nb):
                if b in task:
                    continue
                have = Counter(inv[b]) & Counter(un)
                room = 3 - len(inv[b])
                base = list(have.elements())
                rest = list((Counter(un) - have).elements())
                for k in range(min(room, len(rest)), -1, -1):
                    if k == 0 and not base:
                        continue
                    for grp in set(itertools.combinations(sorted(rest), k)):
                        mv, seq = tour(pos[b], list(grp), t)
                        n = len(grp) + len(base)
                        late = max(0, mv + len(grp) - rub)
                        score = LATE_W * late + (mv + len(grp)) / n
                        if best is None or score < best[0]:
                            best = (score, b, seq, base)
            if best is None:
                break
            _, b, seq, base = best
            task[b] = [oid, list(seq)]
            for ty in base + seq:
                un.remove(ty)
    acts = []
    used = set()
    for b in range(nb):
        p = pos[b]
        if b in task:
            oid, picks = task[b]
            t, rub, rem, cur = orders[oid]
            if picks:
                ty = picks[0]
                here = [iid for iid, c in M.access[ty] if c == p]
                if here:
                    picks.pop(0)
                    acts.append({"bot": b, "action": "pick_up", "item_id": here[0]})
                else:
                    acts.append({"bot": b, "action": M.step(p, [c for _, c in M.access[ty]])[0] or "wait"})
                continue
            tr = trucks[t]
            if cur and tr["state"] == "docked" and p in M.load[t]:
                acts.append({"bot": b, "action": "load"})
                continue
            dd = M.dload(p, t)
            if cur and (tr["state"] == "docked" or tr["rounds_until_back"] <= dd + MARGIN):
                acts.append({"bot": b, "action": M.step(p, M.load[t])[0] or "wait"})
            elif not cur and rub <= dd + MARGIN + 2:
                # next order: wait close to the truck
                acts.append({"bot": b, "action": "wait" if dd <= 3 and p not in M.row else (M.step(p, M.load[t])[0] or "wait") if dd > 3 else "wait"})
            else:
                acts.append({"bot": b, "action": "wait" if p not in M.row else (M.step(p, M.park)[0] or "wait")})
            continue
        done = False
        for t, tr in enumerate(trucks):
            if tr["state"] == "docked" and tr.get("order") and p in M.load[t]:
                rem = Counter(tr["order"]["items_required"]) - Counter(tr["order"]["items_delivered"])
                if any(rem[ty] > 0 for ty in inv[b]):
                    acts.append({"bot": b, "action": "load"})
                    done = True
                    break
        if done:
            continue
        global PARKS
        if PARKS is None:
            PARKS = park_cells(nb)
        free = [c for c in PARKS if c not in used] or PARKS
        mv, g = M.step(p, free)
        used.add(g)
        acts.append({"bot": b, "action": mv or "wait"})
    # Collision-aware execution in bot-id order (moves into occupied cells fail; spawn is exempt).
    spawn = tuple(s["bots"][0]["position"]) if False else None
    occ = Counter(pos)
    for b in range(nb):
        a = acts[b]
        mv = a["action"]
        if not mv.startswith("move_"):
            STUCKC[b] = 0
            continue
        dx, dy = {"move_up": (0, -1), "move_down": (0, 1), "move_left": (-1, 0), "move_right": (1, 0)}[mv]
        x, y = M.cells[pos[b]]
        tgt = M.ix.get((x + dx, y + dy))
        if tgt is not None and (occ[tgt] == 0 or tgt == SPAWN):
            occ[pos[b]] -= 1
            occ[tgt] += 1
            STUCKC[b] = 0
            continue
        STUCKC[b] += 1
        alt = None
        if STUCKC[b] > STUCK:
            frees = [v for v in M.nb[pos[b]] if occ[v] == 0 or v == SPAWN]
            if frees:
                alt = frees[(rnd + b) % len(frees)]
        if alt is not None:
            x1, y1 = M.cells[alt]
            acts[b] = {"bot": b, "action": DIRS[(x1 - x, y1 - y)]}
            occ[pos[b]] -= 1
            occ[alt] += 1
        else:
            acts[b] = {"bot": b, "action": "wait"}
    for t, tr in enumerate(trucks):
        o = tr.get("order")
        if o:
            e = OT.setdefault(o["id"], {"reveal": rnd})
            if tr["state"] == "docked" and "dock" not in e:
                e["dock"] = rnd
            if tr["state"] == "leaving" and "done" not in e:
                e["done"] = rnd
    return acts


def main():
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        m = json.loads(line)
        k = m.get("type")
        if k == "hello":
            print(json.dumps({"type": "ready", "protocol_version": 1}), flush=True)
        elif k == "game_state":
            print(json.dumps({"round": m["round"], "actions": decide(m)}), flush=True)
        elif k in ("game_over", "game_end"):
            if os.environ.get("P_STATS"):
                ds = [e for e in OT.values() if "done" in e and "dock" in e and e["reveal"] > 30]
                with open(os.environ["P_STATS"], "a") as f:
                    f.write("orders %d reveal->dock %.1f dock->done %.1f\n" % (len(ds), sum(e["dock"] - e["reveal"] for e in ds) / max(1, len(ds)), sum(e["done"] - e["dock"] for e in ds) / max(1, len(ds))))
            break


if __name__ == "__main__":
    main()
