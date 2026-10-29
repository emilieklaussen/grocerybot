"""Where does a docked truck's waiting time go? (Nightmare plan, step 1)

  python3 tools/dwell.py STORE SEED [SEED...]

For every round a truck is docked with its order incomplete, the remaining units are
classified by what holds them up, and the round is charged to the slowest cause:
  unassigned   - no bot has the unit planned or carried
  picking      - planned, not yet picked
  elsewhere    - carried, but the carrier's next stop is another truck or a pickup
  travel       - carried, heading to this truck and got closer this round
  blocked      - carried, heading to this truck but did not get closer
  at_bay       - carrier is on one of the truck's load cells
"""
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bot  # noqa: E402
import sim  # noqa: E402

ORDER = ["unassigned", "picking", "elsewhere", "blocked", "travel", "at_bay"]
store = sys.argv[1]
charge = Counter()
dwell_rounds = []
for seed in map(int, sys.argv[2:]):
    eng = sim.Engine(sim.load_layout(store), seed=seed)
    brain = bot.Brain()
    last_dist = {}
    docked_since = {}
    while not eng.done():
        obs = eng.observation()
        acts = brain.decide(obs)
        st = brain.store
        pos = {b["id"]: tuple(b["position"]) for b in obs["bots"]}
        for t in obs["trucks"]:
            tid = t["id"]
            if t["state"] != "docked":
                if tid in docked_since:
                    dwell_rounds.append(obs["round"] - docked_since.pop(tid))
                continue
            docked_since.setdefault(tid, obs["round"])
            need = Counter(t["order"]["items_required"]) - Counter(t["order"]["items_delivered"])
            if not need:
                continue
            causes = []
            carried = 0
            for bid, c in brain.held_pref.items():
                n = sum(v for (ty, tr), v in c.items() if tr == tid)
                if not n:
                    continue
                carried += n
                p = pos[bid]
                d = st.d_load(p, tid)[0]
                route = brain.routes.get(bid) or ()
                first = route[0] if route else None
                if p in st.load_cells[tid]:
                    causes.append("at_bay")
                elif first is not None and not (first[0] == "L" and first[1] == tid):
                    causes.append("elsewhere")
                elif d < last_dist.get((bid, tid), d + 1):
                    causes.append("travel")
                else:
                    causes.append("blocked")
                last_dist[(bid, tid)] = d
            planned = sum(1 for picks in brain.plans.values() for p in picks if p[2] == tid)
            left = sum(need.values()) - carried
            if left > planned:
                causes.append("unassigned")
            if planned and left > 0:
                causes.append("picking")
            if causes:
                charge[min(causes, key=ORDER.index)] += 1
        eng.step(acts)
    print(f"seed {seed}: score {eng.s['score']} orders {eng.s['orders_completed']}", flush=True)
total = sum(charge.values())
dwell_rounds.sort()
print(f"docked rounds: median {dwell_rounds[len(dwell_rounds)//2]}, mean {sum(dwell_rounds)/len(dwell_rounds):.1f}")
for k in ORDER:
    print(f"  {k:10s} {100 * charge[k] / total:5.1f}%")
