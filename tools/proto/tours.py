"""Prototype Nightmare controller v2: one truck per trip, orders split into pick tours (no collisions; SIM_NOCOLL=1).

Each bot has at most one task: (truck, [types to pick]) -> pick them in tour order, then load at that truck.
Unclaimed needs of each truck (earliest deadline first) are grouped into tours of <= room items and given to
the free bot / group with the best score = LATE_W * lateness + moves per item.
Env: P_LATE_W, P_MARGIN, P_BUSY (allow bots with a task to take more of the same truck), P_STATS, P_TRACE.
"""
import itertools
import json
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from stock import Map  # noqa: E402

LATE_W = float(os.environ.get("P_LATE_W", "3"))
MARGIN = int(os.environ.get("P_MARGIN", "1"))
PARK_ROW = os.environ.get("P_PARK", "mid")
STATS = Counter()
OT = {}
M = None
far = None
task = {}  # bot -> [truck, [types still to pick]]
nxt = {}   # bot -> queued [truck, [types]] taken when the current task ends
CHAIN = int(os.environ.get("P_CHAIN", "0"))
STEAL = float(os.environ.get("P_STEAL", "-1"))
STOCK = float(os.environ.get("P_STOCK", "0"))
SFAR = float(os.environ.get("P_SFAR", "0"))  # only stock types at least this far (mean to trucks)
stock_goal = {}  # bot -> type it is fetching as stock


def tour(p, types, t):
    """Best (moves, final picks order) for a bot at p picking types then loading truck t."""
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
    rem = {}
    for t, tr in enumerate(trucks):
        o = tr.get("order")
        if o and tr["state"] != "leaving":
            rem[t] = Counter(o["items_required"]) - Counter(o["items_delivered"])
        else:
            rem[t] = Counter()
    # drop finished / stale tasks
    for b in list(task):
        t, picks = task[b]
        if not rem[t] or not (Counter(inv[b]) & rem[t]) and not picks:
            del task[b]
            if b in nxt:
                task[b] = nxt.pop(b)
    for b in list(nxt):
        if not rem[nxt[b][0]]:
            del nxt[b]
    # claimed = held items of task bots for their truck + their remaining picks
    claim = {t: Counter() for t in rem}
    for b, (t, picks) in task.items():
        c = Counter(inv[b]) & rem[t]
        claim[t] += c + Counter(picks)
    for b, (t, picks) in nxt.items():
        claim[t] += Counter(picks)
    # trim over-claims (another bot delivered): drop picks beyond need
    for b, (t, picks) in list(nxt.items()) + list(task.items()):
        over = claim[t] - rem[t]
        for ty in list(picks):
            if over[ty] > 0:
                picks.remove(ty)
                over[ty] -= 1
                claim[t][ty] -= 1
    # STEAL: an idle bot takes a not-yet-started pick from a task bot when it would deliver it sooner
    if STEAL >= 0:
        for b in list(task):
            t, picks = task[b]
            if len(picks) < 1:
                continue
            eta = tour(pos[b], picks, t)[0] + len(picks)
            rub = trucks[t]["rounds_until_back"]
            if eta <= rub + STEAL:
                continue
            for ty in list(picks[1:] if len(picks) > 1 else []) + ([picks[0]] if False else []):
                idle = [x for x in range(nb) if x not in task and len(inv[x]) < 3]
                if not idle:
                    break
                bi = min(idle, key=lambda x: tour(pos[x], [ty], t)[0])
                e2 = tour(pos[bi], [ty], t)[0] + 1
                rest = [x for x in picks if x != ty] + [x for x in picks if x == ty][1:]
                e1 = tour(pos[b], rest, t)[0] + len(rest)
                if max(e1, e2) + 1 < eta:
                    picks.remove(ty)
                    task[bi] = [t, [ty]]
                    eta = max(e1, e2)
                    if eta <= rub + STEAL:
                        break
    # assign unclaimed needs, earliest truck first
    order_t = sorted(rem, key=lambda t: trucks[t]["rounds_until_back"])
    for t in order_t:
        un = list((rem[t] - claim[t]).elements())
        if not un:
            continue
        rub = trucks[t]["rounds_until_back"]
        while un:
            best = None
            cands = []
            for b in range(nb):
                if b not in task:
                    cands.append((b, pos[b], 0, Counter(inv[b]), 3 - len(inv[b])))
                elif CHAIN and b not in nxt:
                    tt, pk = task[b]
                    mv0, _ = tour(pos[b], pk, tt)
                    lc = min(M.load[tt], key=lambda c: M.d[pos[b]][c]) if not pk else M.load[tt][1]
                    t0 = max(mv0 + len(pk), trucks[tt]["rounds_until_back"]) + 1
                    left = Counter(inv[b]) - rem[tt]
                    cands.append((b, lc, t0, left, 3 - sum(left.values())))
            for b, bp, t0, binv, room in cands:
                have = binv & Counter(un)
                # loose held items of the needed types are free
                base = list(have.elements())
                rest = list((Counter(un) - have).elements())
                kmax = min(room, len(rest))
                sizes = range(kmax, -1, -1)
                for k in sizes:
                    if k == 0 and not base:
                        continue
                    for grp in set(itertools.combinations(sorted(rest), k)):
                        mv, seq = tour(bp, list(grp), t)
                        n = len(grp) + len(base)
                        late = max(0, t0 + mv + len(grp) - rub)
                        score = LATE_W * late + (mv + len(grp)) / n
                        if best is None or score < best[0]:
                            best = (score, b, seq, base)
            if best is None:
                break
            _, b, seq, base = best
            if b in task:
                nxt[b] = [t, list(seq)]
            else:
                task[b] = [t, list(seq)]
            for ty in base + seq:
                un.remove(ty)
    acts = []
    used = set()
    for b in list(stock_goal):
        if b in task:
            del stock_goal[b]
    loose = Counter()
    for b in range(nb):
        if b in task:
            loose += Counter(inv[b]) - rem[task[b][0]]
        else:
            loose += Counter(inv[b])
    deficit = {ty: STOCK - loose[ty] - sum(1 for g in stock_goal.values() if g == ty) for ty in M.types}
    global far
    if far is None:
        far = {ty: sum(min(M.dload(c, t) for _, c in M.access[ty]) for t in range(len(trucks))) / len(trucks) for ty in M.types}
    for b in range(nb):
        p = pos[b]
        if b in task:
            t, picks = task[b]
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
            if tr["state"] == "docked" and p in M.load[t]:
                acts.append({"bot": b, "action": "load"})
                continue
            dd = M.dload(p, t)
            if tr["state"] == "docked" or tr["rounds_until_back"] <= dd + MARGIN:
                acts.append({"bot": b, "action": M.step(p, M.load[t])[0] or "wait"})
            else:
                acts.append({"bot": b, "action": "wait" if p not in M.row else (M.step(p, M.park)[0] or "wait")})
            continue
        # idle: opportunistic load if standing at a docked truck that needs what we hold
        done = False
        for t, tr in enumerate(trucks):
            if tr["state"] == "docked" and p in M.load[t] and any(rem[t][ty] > 0 for ty in inv[b]):
                acts.append({"bot": b, "action": "load"})
                done = True
                break
        if done:
            continue
        if STOCK > 0 and len(inv[b]) < 3:
            if b not in stock_goal or deficit.get(stock_goal[b], 0) < 0:
                cand = [ty for ty in M.types if deficit[ty] > 0 and far[ty] >= SFAR]
                if cand:
                    stock_goal[b] = min(cand, key=lambda ty: (-deficit[ty] + (0 if ty in inv[b] else 0.5), min(M.d[p][c] for _, c in M.access[ty])))
                    deficit[stock_goal[b]] -= 1
                else:
                    stock_goal.pop(b, None)
            if b in stock_goal:
                ty = stock_goal[b]
                here = [iid for iid, c in M.access[ty] if c == p]
                if here:
                    acts.append({"bot": b, "action": "pick_up", "item_id": here[0]})
                    stock_goal.pop(b)
                else:
                    acts.append({"bot": b, "action": M.step(p, [c for _, c in M.access[ty]])[0] or "wait"})
                continue
        if PARK_ROW == "stay" and p not in M.row:
            acts.append({"bot": b, "action": "wait"})
            continue
        free = [c for c in M.park if c not in used] or M.park
        mv, g = M.step(p, free)
        used.add(g)
        acts.append({"bot": b, "action": mv or "wait"})
    # stats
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
    STATS["idle"] += nb - len(task)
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
                    dn = sorted(e["done"] for e in OT.values() if "done" in e)
                    f.write("done by 50/100/200/300/400/500: %s\n" % [sum(1 for x in dn if x < r) for r in (50, 100, 200, 300, 400, 500)])
                    f.write("orders %d reveal->dock %.1f dock->done %.1f\n" % (len(ds), sum(e["dock"] - e["reveal"] for e in ds) / len(ds), sum(e["done"] - e["dock"] for e in ds) / len(ds)))
            break


if __name__ == "__main__":
    main()
