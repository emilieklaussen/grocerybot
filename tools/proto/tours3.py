"""Tours with up to two orders per trip (no collisions; SIM_NOCOLL=1).

task[b] = {"picks": [types in tour order], "legs": [[order id, [types to deliver]], ...] in delivery order}.
Assignment: each order's unclaimed items (earliest deadline first) go to the free bot / group with the best
LATE_W x total lateness + moves per item, where a group may add items of one other order whose truck lies
within PAIR_D of the first one (delivered second).
Env: P_LATE_W, P_PAIR (0/1), P_PAIR_D, P_MARGIN, P_STATS.
"""
import itertools
import json
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from stock import Map  # noqa: E402

LATE_W = float(os.environ.get("P_LATE_W", "0.1"))
MARGIN = int(os.environ.get("P_MARGIN", "1"))
PAIR = int(os.environ.get("P_PAIR", "1"))
PAIR_D = float(os.environ.get("P_PAIR_D", "8"))
STATS = Counter()
OT = {}
M = None
task = {}
last_inv = {}


def route(p, picks, trucks_seq):
    """Best pick order for `picks` from p, then the trucks in trucks_seq. Returns (moves, pick order, arrival per truck)."""
    best = None
    for perm in set(itertools.permutations(picks)):
        c, mv, seq = p, 0, []
        for ty in perm:
            nc = min((cc for _, cc in M.access[ty]), key=lambda cc: M.d[c][cc])
            mv += M.d[c][nc] + 1
            c = nc
            seq.append(ty)
        arr = []
        for t in trucks_seq:
            lc = min(M.load[t], key=lambda x: M.d[c][x])
            mv += M.d[c][lc] + 1
            c = lc
            arr.append(mv)
        if best is None or mv < best[0]:
            best = (mv, seq, arr)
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
    orders = {}
    for t, tr in enumerate(trucks):
        o = tr.get("order")
        if o and tr["state"] != "leaving":
            rem = Counter(o["items_required"]) - Counter(o["items_delivered"])
            if rem:
                orders[o["id"]] = (t, tr["rounds_until_back"], rem)
    # update tasks
    for b in list(task):
        tk = task[b]
        gained = Counter(inv[b]) - Counter(last_inv.get(b, []))
        for ty, k in gained.items():
            for _ in range(k):
                if ty in tk["picks"]:
                    tk["picks"].remove(ty)
        pend = Counter(tk["picks"])
        held = Counter(inv[b])
        legs = []
        for oid, types in tk["legs"]:
            if oid not in orders:
                continue
            types = [x for x in types if orders[oid][2][x] > 0]
            have = Counter(types) & (held + pend)
            held_used = Counter(types) & held
            held -= held_used
            pend -= (Counter(types) - held_used) & pend
            types = list(have.elements())
            if types:
                legs.append([oid, types])
        tk["legs"] = legs
        if not legs:
            del task[b]
    for b in range(nb):
        last_inv[b] = list(inv[b])
    claim = {oid: Counter() for oid in orders}
    for b, tk in task.items():
        for oid, types in tk["legs"]:
            c = Counter(types) & (orders[oid][2] - claim[oid])
            claim[oid] += c
    free = [b for b in range(nb) if b not in task]
    for oid in sorted(orders, key=lambda o: orders[o][1]):
        t, rub, rem = orders[oid]
        while True:
            un = list((rem - claim[oid]).elements())
            if not un:
                break
            best = None
            for b in free:
                if b in task:
                    continue
                room = 3 - len(inv[b])
                have = Counter(inv[b]) & Counter(un)
                base = list(have.elements())
                rest = list((Counter(un) - have).elements())
                for k in range(min(room, len(rest)), -1, -1):
                    if k == 0 and not base:
                        continue
                    for grp in set(itertools.combinations(sorted(rest), k)):
                        mv, seq, arr = route(pos[b], list(grp), [t])
                        n = len(grp) + len(base)
                        late = max(0, arr[0] - rub)
                        sc = LATE_W * late + mv / n
                        if best is None or sc < best[0]:
                            best = (sc, b, list(grp), base, None, [], [])
                        # pair with another order
                        r2 = room - k
                        if PAIR and r2 > 0:
                            for oid2, (t2, rub2, rem2) in orders.items():
                                if oid2 == oid or min(M.d[a][c] for a in M.load[t] for c in M.load[t2]) > PAIR_D:
                                    continue
                                un2 = list((rem2 - claim[oid2]).elements())
                                have2 = (Counter(inv[b]) - have) & Counter(un2)
                                base2 = list(have2.elements())
                                rest2 = list((Counter(un2) - have2).elements())
                                for k2 in range(min(r2, len(rest2)), 0, -1):
                                    for g2 in set(itertools.combinations(sorted(rest2), k2)):
                                        for order_t in ([t, t2], [t2, t]):
                                            mv2, seq2, arr2 = route(pos[b], list(grp) + list(g2), order_t)
                                            a1 = arr2[order_t.index(t)]
                                            a2 = arr2[order_t.index(t2)]
                                            n2 = n + len(g2) + len(base2)
                                            late2 = max(0, a1 - rub) + max(0, a2 - rub2)
                                            sc2 = LATE_W * late2 + mv2 / n2
                                            if sc2 < best[0]:
                                                best = (sc2, b, list(grp), base, (oid2, order_t[0] == t), list(g2), base2)
            if best is None:
                break
            _, b, grp, base, pair, g2, base2 = best
            legs = [[oid, list(grp) + list(base)]]
            picks = list(grp)
            claim[oid] += Counter(grp) + Counter(base)
            if pair:
                oid2, first = pair
                leg2 = [oid2, list(g2) + list(base2)]
                claim[oid2] += Counter(g2) + Counter(base2)
                legs = legs + [leg2] if first else [leg2] + legs
                picks += list(g2)
            task[b] = {"picks": picks, "legs": legs}
    acts = []
    used = set()
    for b in range(nb):
        p = pos[b]
        if b in task:
            tk = task[b]
            if tk["picks"]:
                trs = [orders[o][0] for o, _ in tk["legs"]]
                _, seq, _ = route(p, tk["picks"], trs)
                ty = seq[0]
                here = [iid for iid, c in M.access[ty] if c == p]
                if here:
                    acts.append({"bot": b, "action": "pick_up", "item_id": here[0]})
                else:
                    acts.append({"bot": b, "action": M.step(p, [c for _, c in M.access[ty]])[0] or "wait"})
                continue
            oid, types = tk["legs"][0]
            t = orders[oid][0]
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
        freec = [c for c in M.park if c not in used] or M.park
        mv, g = M.step(p, freec)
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
    for a in acts:
        STATS["act_" + a["action"].split("_")[0]] += 1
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
                    f.write(json.dumps(STATS) + "\n")
                    f.write("orders %d reveal->dock %.1f dock->done %.1f\n" % (len(ds), sum(e["dock"] - e["reveal"] for e in ds) / max(1, len(ds)), sum(e["done"] - e["dock"] for e in ds) / max(1, len(ds))))
            break


if __name__ == "__main__":
    main()
