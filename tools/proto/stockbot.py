"""Stock-first prototype (no collisions; SIM_NOCOLL=1): bots keep the fleet stocked with every item type and
deliver from stock.

Every round (stateless greedy):
  1. needs (truck, type) of every visible order; held items are matched to needs (docked / soonest truck
     first, nearest holder) -> deliveries.
  2. uncovered needs -> fetch tasks for bots with room (min d(bot,item) + d(item,truck)), soonest truck first.
  3. bots with room and no task restock: pick the type with the lowest fleet count (held + being fetched)
     below P_K copies, nearest copy (batching follows from nearness).
  4. otherwise park near the trucks.
Env: P_K (target copies per type), P_MARGIN (go to an away truck when rub <= d + margin).
"""
import json
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from stock import Map  # noqa: E402

K = int(os.environ.get("P_K", "2"))
MARGIN = int(os.environ.get("P_MARGIN", "1"))
M = None
PARK = None


def nearest(p, ty):
    return min(M.access[ty], key=lambda ic: M.d[p][ic[1]])


def decide(s):
    global M, PARK
    if M is None:
        M = Map(s)
        rowy = min(M.cells[c][1] for c in M.row)
        load = {c for l in M.load for c in l}
        cand = [c for c in range(len(M.cells)) if c not in load and M.cells[c][1] in (rowy, rowy + 1) and c not in {a for v in M.access.values() for _, a in v}]
        PARK = cand or M.park
    bots = s["bots"]
    nb = len(bots)
    pos = [M.ix[tuple(b["position"])] for b in bots]
    inv = [list(b["inventory"]) for b in bots]
    trucks = s["trucks"]
    need = []  # (rub, truck, type)
    for t, tr in enumerate(trucks):
        o = tr.get("order")
        if o and tr["state"] != "leaving":
            rem = Counter(o["items_required"]) - Counter(o["items_delivered"])
            for ty, k in rem.items():
                need += [(tr["rounds_until_back"], t, ty)] * k
    need.sort()
    free = [Counter(inv[b]) for b in range(nb)]
    deliver = [[] for _ in range(nb)]  # trucks with items for them
    uncovered = []
    for rub, t, ty in need:
        hold = [b for b in range(nb) if free[b][ty] > 0]
        if hold:
            b = min(hold, key=lambda b: M.dload(pos[b], t))
            free[b][ty] -= 1
            deliver[b].append((rub, t))
        else:
            uncovered.append((rub, t, ty))
    task = [None] * nb  # ("fetch", ty, item, cell)
    room = [3 - len(inv[b]) for b in range(nb)]
    for rub, t, ty in uncovered:
        cand = [b for b in range(nb) if room[b] > 0 and task[b] is None]
        if not cand:
            break
        best = None
        for b in cand:
            iid, c = nearest(pos[b], ty)
            v = M.d[pos[b]][c] + M.dload(c, t)
            if best is None or v < best[0]:
                best = (v, b, iid, c)
        _, b, iid, c = best
        task[b] = ("fetch", ty, iid, c)
        room[b] -= 1
    # restock
    count = Counter()
    for b in range(nb):
        count.update(inv[b])
    for b in range(nb):
        if task[b]:
            count[task[b][1]] += 1
    for b in range(nb):
        if task[b] is None and room[b] > 0 and not any(rub <= M.dload(pos[b], t) + MARGIN for rub, t in deliver[b]):
            types = [ty for ty in M.types if count[ty] < K]
            if types:
                ty = min(types, key=lambda ty: (count[ty], M.d[pos[b]][nearest(pos[b], ty)[1]]))
                iid, c = nearest(pos[b], ty)
                task[b] = ("stock", ty, iid, c)
                count[ty] += 1
    acts = []
    used = set()
    for b in range(nb):
        p = pos[b]
        # load if standing at a docked truck that needs something we hold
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
        # urgent delivery: a docked / soon truck we carry items for
        urg = [(rub, t) for rub, t in deliver[b] if rub <= M.dload(p, t) + MARGIN]
        if urg:
            t = min(urg)[1]
            acts.append({"bot": b, "action": M.step(p, M.load[t])[0] or "wait"})
            continue
        if task[b]:
            _, ty, iid, c = task[b]
            if p == c:
                acts.append({"bot": b, "action": "pick_up", "item_id": iid})
            else:
                acts.append({"bot": b, "action": M.step(p, [c])[0] or "wait"})
            continue
        if deliver[b]:
            t = min(deliver[b])[1]
            dd = M.dload(p, t)
            acts.append({"bot": b, "action": M.step(p, M.load[t])[0] if dd > 3 else "wait"} if True else None)
            continue
        freec = [c for c in PARK if c not in used] or PARK
        mv, g = M.step(p, freec)
        used.add(g)
        acts.append({"bot": b, "action": mv or "wait"})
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
            break


if __name__ == "__main__":
    main()
