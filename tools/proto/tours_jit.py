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
from stock import Map  # noqa: E402

LATE_W = float(os.environ.get("P_LATE_W", "0.1"))
MKS = int(os.environ.get("P_MK", "0"))
GLOBAL = int(os.environ.get("P_GLOBAL", "0"))
SDET = float(os.environ.get("P_SDET", "-1"))   # opportunistic stock: max extra moves per stock pick (-1 off)
SMAX = int(os.environ.get("P_SMAX", "1"))      # stock only types held loose fewer than SMAX times
spick = {}
loose = Counter()


def add_stock(b, t, p, inv_b, picks):
    room = 3 - len(inv_b) - len(picks)
    sp = []
    if SDET < 0 or room <= 0:
        spick[b] = sp
        return
    base = tour(p, picks, t)[0]
    while room > 0:
        best = None
        for ty in M.types:
            if loose[ty] >= SMAX:
                continue
            mv = tour(p, picks + sp + [ty], t)[0]
            d = mv - base
            if d <= SDET and (best is None or d < best[0]):
                best = (d, ty, mv)
        if best is None:
            break
        sp.append(best[1])
        loose[best[1]] += 1
        base = best[2]
        room -= 1
    spick[b] = sp
PAIR = int(os.environ.get("P_PAIR", "0"))
PAIR_D = float(os.environ.get("P_PAIR_D", "6"))
side = {}  # bot -> [second order id, types for it]
MARGIN = int(os.environ.get("P_MARGIN", "1"))
PEEK = int(os.environ.get("P_PEEK", "0"))
STAY = float(os.environ.get("P_STAY", "3"))
TRIP = float(os.environ.get("P_TRIP", "22"))
STATS = Counter()
JIT = float(os.environ.get("P_JIT", "-1"))
FULL = int(os.environ.get("P_FULL", "0"))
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
    bots = s["bots"]
    nb = len(bots)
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
        if not picks and not spick.get(b) and not (Counter(inv[b]) & rem):
            del task[b]
    for b in list(spick):
        if b not in task:
            del spick[b]
    loose.clear()
    for b in range(nb):
        if b in task:
            loose.update(Counter(inv[b]) - orders[task[b][0]][2])
        else:
            loose.update(inv[b])
    for b, sp in spick.items():
        loose.update(sp)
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
    # current planned makespan per order (latest ETA of its tasks)
    mk = {oid: 0.0 for oid in orders}
    for b, (oid, picks) in task.items():
        t = orders[oid][0]
        eta = tour(pos[b], picks, t)[0] + len(picks)
        mk[oid] = max(mk[oid], eta)
    if GLOBAL:
        while True:
            best = None
            for oid in orders:
                t, rub, rem, cur = orders[oid]
                un = list((rem - claim[oid]).elements())
                if not un:
                    continue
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
                                best = (score, b, seq, base, oid)
            if best is None:
                break
            _, b, seq, base, oid = best
            task[b] = [oid, list(seq)]
            add_stock(b, orders[oid][0], pos[b], inv[b], list(seq))
            claim[oid] += Counter(seq) + Counter(base)
    else:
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
                        if FULL and k < min(room, len(rest)):
                            continue
                        for grp in set(itertools.combinations(sorted(rest), k)):
                            mv, seq = tour(pos[b], list(grp), t)
                            n = len(grp) + len(base)
                            if JIT >= 0 and rub - (mv + len(grp)) > JIT:
                                continue
                            late = max(0, mv + len(grp) - max(rub, mk[oid] if MKS else 0))
                            score = LATE_W * late + (mv + len(grp)) / n
                            if best is None or score < best[0]:
                                best = (score, b, seq, base)
                if best is not None and PAIR and len(best[2]) + len(best[3]) < 3:
                    # try adding items of another order whose truck is near this one (deliver there second)
                    sc0, b0, seq0, base0 = best
                    room0 = 3 - len(inv[b0]) - len(seq0)
                    for oid2 in orders:
                        if oid2 == oid or room0 <= 0:
                            continue
                        t2, rub2, rem2, cur2 = orders[oid2]
                        if min(M.d[a][c] for a in M.load[t] for c in M.load[t2]) > PAIR_D:
                            continue
                        un2 = list((rem2 - claim[oid2] - extra.get(oid2, Counter())).elements())
                        for k2 in range(1, min(room0, len(un2)) + 1):
                            for g2 in set(itertools.combinations(sorted(un2), k2)):
                                grp = list(seq0) + list(g2)
                                mv1, sq = tour(pos[b0], grp, t)
                                mv = mv1 + min(M.d[a][c] for a in M.load[t] for c in M.load[t2])
                                n = len(grp) + len(base0)
                                late = max(0, mv1 + len(grp) - rub) + max(0, mv + len(grp) - rub2)
                                score = LATE_W * late + (mv + len(grp)) / n
                                if score < sc0:
                                    sc0 = score
                                    best = (score, b0, seq0, base0, oid2, list(g2))
                if best is None:
                    break
                if len(best) == 6:
                    _, b, seq, base, oid2, g2 = best
                    side[b] = [oid2, list(g2)]
                    extra.setdefault(oid2, Counter()).update(g2)
                    seq = list(seq) + list(g2)
                    for ty in seq[:len(seq) - len(g2)] + base:
                        un.remove(ty)
                    task[b] = [oid, list(seq)]
                    add_stock(b, orders[oid][0], pos[b], inv[b], list(seq))
                    continue
                _, b, seq, base = best[:4]
                mk[oid] = max(mk[oid], tour(pos[b], list(seq), t)[0] + len(seq))
                task[b] = [oid, list(seq)]
                add_stock(b, orders[oid][0], pos[b], inv[b], list(seq))
                for ty in base + seq:
                    un.remove(ty)
    acts = []
    used = set()
    for b in range(nb):
        p = pos[b]
        if b in task:
            oid, picks = task[b]
            t, rub, rem, cur = orders[oid]
            if picks or spick.get(b):
                allp = picks + spick.get(b, [])
                ty = tour(p, allp, t)[1][0] if len(allp) > 1 else allp[0]
                here = [iid for iid, c in M.access[ty] if c == p]
                if here:
                    if ty in picks:
                        picks.remove(ty)
                    else:
                        spick[b].remove(ty)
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
