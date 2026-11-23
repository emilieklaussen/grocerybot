"""Batch planner prototype (no collisions; SIM_NOCOLL=1): trips are built from nearby shelf picks for ANY trucks.

Each free bot gets the set of <= room unclaimed units (order, type) with the best
  (route rounds incl. waiting for trucks) / units + LATE_W x total lateness,
where the route visits the picks in the best order, then the trucks in the best order. Candidate units are the
K closest to the bot. JIT: a set is skipped while one of its trucks would be reached more than P_JIT rounds
before it docks. Greedy over all (bot, set) pairs, best first.
Env: P_LATE_W, P_JIT, P_K, P_MARGIN, P_MAXTR (max trucks per trip).
"""
import itertools
import json
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from stock import Map  # noqa: E402

LATE_W = float(os.environ.get("P_LATE_W", "0.3"))
JIT = float(os.environ.get("P_JIT", "4"))
K = int(os.environ.get("P_K", "7"))
MARGIN = int(os.environ.get("P_MARGIN", "1"))
MAXTR = int(os.environ.get("P_MAXTR", "3"))
M = None
task = {}      # bot -> {"picks": [(oid, type)], "held": [(oid, type)]}
last_inv = {}


def nearest_acc(c, ty):
    return min((cc for _, cc in M.access[ty]), key=lambda cc: M.d[c][cc])


def route(p, picks, trucks, ready):
    """Best (rounds, pick order, truck order) from cell p: picks (types) then trucks (ids) with waiting."""
    best = None
    for pp in set(itertools.permutations(picks)):
        c, t = p, 0
        seq = []
        for ty in pp:
            nc = nearest_acc(c, ty)
            t += M.d[c][nc] + 1
            c = nc
            seq.append(ty)
        for tp in itertools.permutations(trucks):
            cc, tt = c, t
            arr = {}
            for tr in tp:
                lc = min(M.load[tr], key=lambda x: M.d[cc][x])
                tt = max(tt + M.d[cc][lc], ready[tr]) + 1
                cc = lc
                arr[tr] = tt
            if best is None or tt < best[0]:
                best = (tt, seq, list(tp), arr)
    return best


def decide(s):
    global M
    if M is None:
        M = Map(s)
    bots = s["bots"]
    nb = len(bots)
    pos = [M.ix[tuple(b["position"])] for b in bots]
    inv = [list(b["inventory"]) for b in bots]
    trucks = s["trucks"]
    orders = {}  # oid -> (truck, ready, remaining Counter)
    for t, tr in enumerate(trucks):
        o = tr.get("order")
        if o and tr["state"] != "leaving":
            rem = Counter(o["items_required"]) - Counter(o["items_delivered"])
            if rem:
                orders[o["id"]] = (t, tr["rounds_until_back"], rem)
    ready = [0] * len(trucks)
    for oid, (t, r, _) in orders.items():
        ready[t] = r
    # 1. update tasks with picks / loads since last round
    for b in list(task):
        tk = task[b]
        gained = Counter(inv[b]) - Counter(last_inv.get(b, []))
        for ty, k in gained.items():
            for _ in range(k):
                for i, (oid, t2) in enumerate(tk["picks"]):
                    if t2 == ty:
                        tk["held"].append(tk["picks"].pop(i))
                        break
        # held entries must be backed by inventory
        have = Counter(inv[b])
        keep = []
        for oid, ty in tk["held"]:
            if have[ty] > 0 and oid in orders:
                have[ty] -= 1
                keep.append((oid, ty))
        tk["held"] = keep
        tk["picks"] = [(o, t2) for o, t2 in tk["picks"] if o in orders]
    for b in range(nb):
        last_inv[b] = list(inv[b])
    # 2. claims (earliest truck first), trimming what is no longer needed
    claim = {oid: Counter() for oid in orders}
    for b in sorted(task, key=lambda b: 0):
        tk = task[b]
        for lst in ("held", "picks"):
            kept = []
            for oid, ty in tk[lst]:
                if claim[oid][ty] < orders[oid][2][ty]:
                    claim[oid][ty] += 1
                    kept.append((oid, ty))
            tk[lst] = kept
        if not tk["held"] and not tk["picks"]:
            del task[b]
    # 3. greedy batch assignment
    while True:
        un = []
        for oid, (t, r, rem) in orders.items():
            for ty, k in (rem - claim[oid]).items():
                un += [(oid, ty)] * k
        if not un:
            break
        best = None
        for b in range(nb):
            if b in task:
                continue
            room = 3 - len(inv[b])
            loose = Counter(inv[b])
            base = []
            rest = []
            for u in un:
                if loose[u[1]] > 0:
                    loose[u[1]] -= 1
                    base.append(u)
                else:
                    rest.append(u)
            rest.sort(key=lambda u: M.d[pos[b]][nearest_acc(pos[b], u[1])])
            cand = rest[:K]
            for k in range(min(room, len(cand)), -1, -1):
                for grp in set(itertools.combinations(cand, k)):
                    units = list(grp) + base[:3]
                    if not units:
                        continue
                    trs = sorted({orders[o][0] for o, _ in units})
                    if len(trs) > MAXTR:
                        continue
                    tt, seq, tord, arr = route(pos[b], [ty for _, ty in grp], trs, ready)
                    if JIT >= 0 and any(ready[tr] - (arr[tr] - 1) > JIT for tr in trs):
                        continue
                    late = sum(max(0, arr[orders[o][0]] - ready[orders[o][0]]) for o, _ in units)
                    sc = tt / len(units) + LATE_W * late
                    if best is None or sc < best[0]:
                        best = (sc, b, list(grp), base[:3])
        if best is None:
            break
        _, b, grp, base = best
        task[b] = {"picks": list(grp), "held": list(base)}
        for oid, ty in grp + base:
            claim[oid][ty] += 1
    # 4. actions
    acts = []
    for b in range(nb):
        p = pos[b]
        tk = task.get(b)
        if tk:
            trs = sorted({orders[o][0] for o, _ in tk["picks"] + tk["held"]})
            if tk["picks"]:
                _, seq, _, _ = route(p, [ty for _, ty in tk["picks"]], trs, ready)
                ty = seq[0]
                here = [iid for iid, c in M.access[ty] if c == p]
                if here:
                    acts.append({"bot": b, "action": "pick_up", "item_id": here[0]})
                else:
                    acts.append({"bot": b, "action": M.step(p, [c for _, c in M.access[ty]])[0] or "wait"})
                continue
            _, _, tord, _ = route(p, [], trs, ready)
            t = tord[0]
            tr = trucks[t]
            if tr["state"] == "docked" and p in M.load[t]:
                acts.append({"bot": b, "action": "load"})
                continue
            dd = M.dload(p, t)
            if tr["state"] == "docked" or tr["rounds_until_back"] <= dd + MARGIN:
                acts.append({"bot": b, "action": M.step(p, M.load[t])[0] or "wait"})
            else:
                acts.append({"bot": b, "action": "wait" if p not in M.row else (M.step(p, M.park)[0] or "wait")})
            continue
        acts.append({"bot": b, "action": M.step(p, M.park)[0] or "wait"})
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
