"""Oracle headroom test for Easy: per-truck fixed futures; planner with/without future knowledge."""
import sys, random, copy, json
from collections import Counter
sys.path.insert(0, "/home/user/grocerybot"); sys.path.insert(0, "/home/user/grocerybot/tools")
import bot, sim

class FixedEngine(sim.Engine):
    """Each truck draws its orders and trip times from its own stream (policy-independent)."""
    def __init__(self, layout, seed):
        self.streams = {t["id"]: random.Random(seed * 100 + t["id"]) for t in layout["trucks"]}
        self.future = {}
        lo, hi = sim.ORDER_SIZE[layout["store"]]
        types = sorted({i["type"] for i in layout["items"]})
        for tid, r in self.streams.items():
            seq = []
            for k in range(60):
                n = r.randint(lo, hi)
                seq.append(([r.choice(types) for _ in range(n)], r.randint(*sim.AWAY[layout["store"]])))
            self.future[tid] = seq
        self.k = {tid: 0 for tid in self.streams}
        self._init_tid = 0
        super().__init__(layout, seed=seed)
        for t in self.s["trucks"]:
            t["order"]["items_required"] = list(self.future[t["id"]][0][0])
    def new_order(self):
        o = super().new_order()
        return o
    def step(self, actions):
        before = {t["id"]: t["state"] for t in self.s["trucks"]}
        super().step(actions)
        for t in self.s["trucks"]:
            tid = t["id"]
            if t["state"] == "leaving" and before[tid] == "docked":
                self.k[tid] += 1
                t["rounds_until_back"] = self.future[tid][self.k[tid]][1] + 2
            if t["state"] == "away" and before[tid] == "leaving":
                t["order"]["items_required"] = list(self.future[tid][self.k[tid]][0])
                t["order"]["items_delivered"] = []

class OracleSolo(bot.SoloPlanner):
    """SoloPlanner whose search knows each truck's next orders and trip times."""
    def plan_oracle(self, pos, inv, need, ready, fut, kidx):
        st = self.st
        best = [(-1.0, None)]
        trucks = sorted(fut)
        def rec(cur, t, inv, need, ready, kk, points, depth, first):
            if t > 0 and points > 0:
                rate = points / t
                if rate > best[0][0]:
                    best[0] = (rate, first)
            if depth == 0:
                return
            wanted = Counter()
            for tr in trucks:
                wanted |= need.get(tr, Counter())
            wanted -= Counter(inv)
            for tr in trucks:
                hit = Counter(inv) & need.get(tr, Counter())
                if not hit:
                    continue
                dd, lc = st.d_load(cur, tr)
                arrive = max(t + dd, ready[tr]) + 1
                left = need[tr] - hit
                gain = sum(hit.values()) + (5 if not left else 0)
                new_inv = list((Counter(inv) - hit).elements())
                nn, rr, k2 = dict(need), dict(ready), dict(kk)
                if not left:
                    k2[tr] += 1
                    nn[tr] = Counter(fut[tr][k2[tr]][0])
                    rr[tr] = arrive + 2 + fut[tr][k2[tr]][1]
                else:
                    nn[tr] = left
                rec(lc, arrive, new_inv, nn, rr, k2, points + gain, depth - 1, first or ("L", tr, lc))
            if len(inv) < bot.CAPACITY:
                dist = st.dist_from(cur)
                for typ in wanted:
                    cells = sorted((c for c, m in self.reach.items() if typ in m), key=lambda c: dist.get(c, bot.INF))
                    for c in cells[: self.CELLS_PER_TYPE]:
                        dd = dist.get(c, bot.INF)
                        rec(c, t + dd + 1, inv + [typ], need, ready, kk, points, depth - 1, first or ("P", typ, self.reach[c][typ], c))
        rec(pos, 0, list(inv), {tr: Counter(n) for tr, n in need.items()}, dict(ready), dict(kidx), 0, self.DEPTH, None)
        return best[0][1]

def run(seed, oracle):
    eng = FixedEngine(sim.load_layout("easy"), seed)
    b = bot.Brain()
    if oracle:
        orig = b.solo
        def solo(state, bb, need, ready, trucks):
            st = b.store
            if b.solo_planner is None:
                b.solo_planner = OracleSolo(st)
            p, inv = tuple(bb["position"]), list(bb["inventory"])
            here = next((t for t, cells in st.load_cells.items() if p in cells), None)
            docked = {t for t in need if trucks[t]["state"] == "docked"}
            if here in docked and Counter(inv) & need[here]:
                return [{"bot": 0, "action": "load"}]
            fut = {}; kidx = {}; rdy = {}; nd = {}
            for t in state["trucks"]:
                tid = t["id"]
                k = eng.k[tid]
                if t["state"] == "leaving":
                    fut[tid] = eng.future[tid]; kidx[tid] = k
                    nd[tid] = Counter(eng.future[tid][k][0]); rdy[tid] = t["rounds_until_back"]
                else:
                    fut[tid] = eng.future[tid]; kidx[tid] = k
                    nd[tid] = need.get(tid, Counter()); rdy[tid] = 0 if t["state"] == "docked" else t["rounds_until_back"]
            stop = b.solo_planner.plan_oracle(p, inv, nd, rdy, fut, kidx)
            if stop is None:
                return [{"bot": 0, "action": "wait"}]
            if stop[0] == "P":
                if p == stop[3]:
                    return [{"bot": 0, "action": "pick_up", "item_id": stop[2]}]
                goal = {stop[3]}
            else:
                if p in st.load_cells[stop[1]]:
                    return [{"bot": 0, "action": "wait"}]
                goal = {stop[2]}
            dist = st.dist_to_set(frozenset(goal))
            nxt = min(st.nbrs[p] + [p], key=lambda c: (dist.get(c, bot.INF), c != p))
            return [{"bot": 0, "action": bot.MOVES.get((nxt[0] - p[0], nxt[1] - p[1])) or "wait"}]
        b.solo = solo
    while not eng.done():
        eng.step(b.decide(eng.observation()))
    return eng.s["score"]

if __name__ == "__main__":
    mode = sys.argv[1] == "oracle"
    for seed in map(int, sys.argv[2:]):
        print(json.dumps({"store": "easy", "seed": seed, "score": run(seed, mode)}), flush=True)
