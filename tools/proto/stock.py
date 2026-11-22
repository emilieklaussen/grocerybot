"""Prototype Nightmare controller: bots are mobile stock buffers (no collision handling; run with SIM_NOCOLL=1).

Every round:
  1. needs = (truck, type) units still required by every visible order
  2. held loose items cover needs (earliest truck first, nearest holder)
  3. uncovered needs become fetch tasks for bots with room
  4. free bots restock the type with the largest deficit (target STOCK copies held loose per type)
Env: P_STOCK (copies per type), P_MARGIN (rounds early at the bay), P_SAME (fill up with the same type).
"""
import json
import os
import sys
from collections import Counter, deque

STOCK = float(os.environ.get("P_STOCK", "2"))
MARGIN = int(os.environ.get("P_MARGIN", "2"))
SAME = int(os.environ.get("P_SAME", "1"))
ONE = int(os.environ.get("P_ONE", "0"))
SKIPURG = int(os.environ.get("P_SKIPURG", "0"))
DIRS = {(0, -1): "move_up", (0, 1): "move_down", (-1, 0): "move_left", (1, 0): "move_right"}


class Map:
    def __init__(self, s):
        g = s["grid"]
        self.w, self.h = g["width"], g["height"]
        blocked = {tuple(c) for c in g["walls"]} | {tuple(i["position"]) for i in s["items"]}
        self.cells = [(x, y) for y in range(self.h) for x in range(self.w) if (x, y) not in blocked]
        self.ix = {c: k for k, c in enumerate(self.cells)}
        n = len(self.cells)
        self.nb = [[self.ix[(x + dx, y + dy)] for dx, dy in DIRS if (x + dx, y + dy) in self.ix] for (x, y) in self.cells]
        self.d = []
        for a in range(n):
            dist = [10 ** 6] * n
            dist[a] = 0
            q = deque([a])
            while q:
                u = q.popleft()
                for v in self.nb[u]:
                    if dist[v] > dist[u] + 1:
                        dist[v] = dist[u] + 1
                        q.append(v)
            self.d.append(dist)
        # access[type] = [(item_id, cell)]
        self.access = {}
        for it in s["items"]:
            x, y = it["position"]
            for dx, dy in DIRS:
                c = (x + dx, y + dy)
                if c in self.ix:
                    self.access.setdefault(it["type"], []).append((it["id"], self.ix[c]))
        self.types = sorted(self.access)
        self.load = [[self.ix[tuple(c)] for c in t["load_cells"]] for t in s["trucks"]]
        loadrow = {tuple(c)[1] for t in s["trucks"] for c in t["load_cells"]}
        self.row = {self.ix[c] for c in self.cells if c[1] in loadrow}
        # parking: the cross rows between shelf blocks (not bay row, not bottom-most if possible)
        mid = [c for c in self.cells if c[1] not in loadrow and all((c[0], c[1] + dy) in self.ix or True for dy in (0,))]
        rows = Counter(c[1] for c in self.cells)
        full = sorted(y for y, k in rows.items() if k >= self.w - 2 and y not in loadrow)
        self.park = [self.ix[c] for c in self.cells if c[1] in full[:1]] or [self.ix[c] for c in mid]

    def dload(self, a, t):
        return min(self.d[a][c] for c in self.load[t])

    def step(self, a, goals):
        best = min(goals, key=lambda g: self.d[a][g])
        if best == a:
            return None, best
        for v in self.nb[a]:
            if self.d[v][best] == self.d[a][best] - 1:
                x0, y0 = self.cells[a]
                x1, y1 = self.cells[v]
                return DIRS[(x1 - x0, y1 - y0)], best
        return None, best


M = None
prev_fetch = {}   # bot -> type it was fetching last round (stickiness)
prev_hold = {}    # (bot, type) -> truck
STATS = Counter()
OT = {}  # order id -> dict(reveal, rub, held, dock, done)


def decide(s):
    global M, prev_fetch, prev_hold
    if M is None:
        M = Map(s)
    bots = s["bots"]
    nbots = len(bots)
    pos = [M.ix[tuple(b["position"])] for b in bots]
    inv = [list(b["inventory"]) for b in bots]
    trucks = s["trucks"]
    # 1. needs
    needs = []  # (deadline, truck, type)
    for t, tr in enumerate(trucks):
        o = tr.get("order")
        if not o or tr["state"] == "leaving":
            continue
        rem = Counter(o["items_required"]) - Counter(o["items_delivered"])
        dl = tr["rounds_until_back"] if tr["state"] != "docked" else 0
        for ty, k in rem.items():
            needs += [(dl, t, ty)] * k
    needs.sort()
    # 2. cover with held items
    loose = {b: Counter(inv[b]) for b in range(nbots)}
    hold = {b: [] for b in range(nbots)}  # (truck, type)
    uncovered = []
    for dl, t, ty in needs:
        cands = [b for b in range(nbots) if loose[b][ty] > 0]
        if cands:
            b = min(cands, key=lambda b: M.dload(pos[b], t) - (3 if prev_hold.get((b, ty)) == t else 0))
            loose[b][ty] -= 1
            hold[b].append((t, ty))
        else:
            uncovered.append((dl, t, ty))
    # 3. fetch tasks: a bot with room fetches an uncovered unit
    room = [3 - len(inv[b]) for b in range(nbots)]
    urg = [any(trucks[t]["state"] == "docked" or trucks[t]["rounds_until_back"] <= M.dload(pos[b], t) + MARGIN for t, _ in hold[b]) for b in range(nbots)]
    fetch = {b: [] for b in range(nbots)}
    for dl, t, ty in uncovered:
        best = None
        for b in range(nbots):
            if room[b] <= 0:
                continue
            if ONE and any(x[0] != t for x in hold[b] + fetch[b]):
                continue
            if SKIPURG and urg[b]:
                continue
            here = pos[b]
            acc = min(M.access[ty], key=lambda ic: M.d[here][ic[1]])[1]
            cost = M.d[here][acc] + M.dload(acc, t) + (6 if hold[b] or fetch[b] else 0) - (3 if prev_fetch.get(b) == ty else 0)
            if best is None or cost < best[0]:
                best = (cost, b)
        if best:
            b = best[1]
            room[b] -= 1
            fetch[b].append((t, ty))
    # stock deficit
    held_loose = Counter()
    for b in range(nbots):
        held_loose.update(+loose[b])
    deficit = {ty: STOCK - held_loose[ty] for ty in M.types}
    acts = []
    used_park = set()
    new_fetch, new_hold = {}, {}
    for b in range(nbots):
        p = pos[b]
        a = None
        for t, ty in hold[b]:
            new_hold[(b, ty)] = t
        # load if standing at a docked truck we can serve
        for t, tr in enumerate(trucks):
            if tr["state"] == "docked" and p in M.load[t] and tr.get("order"):
                rem = Counter(tr["order"]["items_required"]) - Counter(tr["order"]["items_delivered"])
                if any(rem[ty] > 0 for ty in inv[b]):
                    a = {"bot": b, "action": "load"}
        if a:
            acts.append(a)
            continue
        urgent = any(trucks[t]["state"] == "docked" or trucks[t]["rounds_until_back"] <= M.dload(p, t) + MARGIN for t, _ in hold[b])
        if fetch[b] and not (urgent and os.environ.get("P_URGENT")):
            t, ty = fetch[b][0]
            new_fetch[b] = ty
            here = [iid for iid, c in M.access[ty] if c == p]
            if here:
                acts.append({"bot": b, "action": "pick_up", "item_id": here[0]})
                continue
            mv, _ = M.step(p, [c for _, c in M.access[ty]])
            acts.append({"bot": b, "action": mv or "wait"})
            continue
        if hold[b]:
            # earliest truck among held commitments
            t = min((trucks[t]["rounds_until_back"], t) for t, _ in hold[b])[1]
            rub = trucks[t]["rounds_until_back"]
            dd = M.dload(p, t)
            if trucks[t]["state"] == "docked" or rub <= dd + MARGIN:
                mv, _ = M.step(p, M.load[t])
                acts.append({"bot": b, "action": mv or "wait"})
            else:
                acts.append({"bot": b, "action": "wait"} if p not in M.row else {"bot": b, "action": M.step(p, M.park)[0] or "wait"})
            continue
        # free: restock
        if len(inv[b]) < 3:
            ty = max(M.types, key=lambda ty: (deficit[ty], -min(M.d[p][c] for _, c in M.access[ty])))
            if deficit[ty] > 0 or (SAME and inv[b] and deficit.get(inv[b][-1], 0) > -1 and False):
                deficit[ty] -= 1
                here = [iid for iid, c in M.access[ty] if c == p]
                if here:
                    acts.append({"bot": b, "action": "pick_up", "item_id": here[0]})
                else:
                    mv, _ = M.step(p, [c for _, c in M.access[ty]])
                    acts.append({"bot": b, "action": mv or "wait"})
                continue
        # park
        free = [c for c in M.park if c not in used_park] or M.park
        mv, g = M.step(p, free)
        used_park.add(g)
        acts.append({"bot": b, "action": mv or "wait"})
    prev_fetch, prev_hold = new_fetch, new_hold
    if os.environ.get("P_TRACE") and 200 <= s["round"] < 230:
        for t, tr in enumerate(trucks):
            if tr["state"] == "docked":
                hs = [(b, M.cells[pos[b]], [x for x in hold[b] if x[0] == t], len(hold[b]), fetch[b], acts[b]["action"]) for b in range(nbots) if any(x[0] == t for x in hold[b])]
                open(os.environ["P_TRACE"], "a").write("r%d T%d unc=%s %s\n" % (s["round"], t, [ty for _, tt, ty in uncovered if tt == t], hs))
    r = s["round"]
    for t, tr in enumerate(trucks):
        o = tr.get("order")
        if o:
            e = OT.setdefault(o["id"], {"reveal": r, "rub": tr["rounds_until_back"]})
            if "held" not in e and not any(tt == t for _, tt, _ in uncovered):
                e["held"] = r
            if tr["state"] == "docked" and "dock" not in e:
                e["dock"] = r
            if tr["state"] == "leaving" and "done" not in e:
                e["done"] = r
    for t, tr in enumerate(trucks):
        STATS["truck_" + tr["state"]] += 1
        if tr["state"] == "docked" and not any(dl == 0 and tt == t for dl, tt, _ in uncovered):
            STATS["docked_all_held"] += 1
    for a in acts:
        STATS["act_" + a["action"].split("_")[0]] += 1
    STATS["held"] += sum(len(i) for i in inv)
    STATS["rounds"] += 1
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
                with open(os.environ["P_STATS"], "a") as f:
                    f.write(json.dumps(STATS) + "\n")
                    ds = [e for e in OT.values() if "done" in e and "dock" in e and "held" in e and e["reveal"] > 30]
                    n = len(ds)
                    f.write("orders %d  reveal->dock %.1f  reveal->allheld %.1f  dock->done %.1f  held-after-dock %.1f\n" % (n,
                        sum(e["dock"] - e["reveal"] for e in ds) / n, sum(e["held"] - e["reveal"] for e in ds) / n,
                        sum(e["done"] - e["dock"] for e in ds) / n, sum(max(0, e["held"] - e["dock"]) for e in ds) / n))
                    f.write("stays %s\n" % sorted(e["done"] - e["dock"] for e in ds))
            break


if __name__ == "__main__":
    main()
