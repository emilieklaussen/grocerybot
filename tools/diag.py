"""In-process diagnostics: run bot.Brain inside the simulator and measure trip efficiency.

  python3 tools/diag.py STORE SEED [SEED...]
For each leg (bot heading to a pickup, or carrying to a docked truck) compares the rounds
it took with the shortest-path distance at the start of the leg.
"""
import os
import sys
from collections import defaultdict

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bot  # noqa: E402
import sim  # noqa: E402

store = sys.argv[1]
agg = defaultdict(lambda: [0, 0, 0])  # kind -> [legs, rounds taken, shortest distance]
roles = defaultdict(int)
for seed in map(int, sys.argv[2:]):
    eng = sim.Engine(sim.load_layout(store), seed=seed)
    brain = bot.Brain()
    legs = {}
    while not eng.done():
        obs = eng.observation()
        acts = brain.decide(obs)
        st = brain.store
        for b in obs["bots"]:
            bid, p = b["id"], tuple(b["position"])
            plan = brain.plans.get(bid)
            held = brain.held_pref.get(bid)
            if plan:
                kind, goal = "to_pickup", frozenset(st.access[plan[0][0]])
            elif held and sum(held.values()):
                trs = [t for (_ty, t), n in held.items() if n]
                docked = [t for t in trs if obs["trucks"][t]["state"] == "docked"]
                kind, goal = ("to_docked_truck", frozenset(st.load_cells[docked[0]])) if docked else ("waiting_truck", None)
            else:
                kind, goal = "idle", None
            roles[kind] += 1
            cur = legs.get(bid)
            if cur and (cur[0] != kind or cur[1] != goal or p in (goal or ())):
                if p in (cur[1] or ()) and cur[0] != "waiting_truck":
                    a = agg[cur[0]]; a[0] += 1; a[1] += obs["round"] - cur[2]; a[2] += cur[3]
                legs.pop(bid)
                cur = None
            if cur is None and goal and p not in goal:
                legs[bid] = (kind, goal, obs["round"], st.dist_to_set(goal).get(p, 0))
        eng.step(acts)
    print(f"seed {seed}: score {eng.s['score']}")
n = sum(roles.values())
print("time share:", {k: f"{100 * v / n:.0f}%" for k, v in roles.items()})
for k, (legs_, took, short) in agg.items():
    print(f"{k:16s} legs {legs_:5d}  avg rounds {took / legs_:5.1f}  avg shortest {short / legs_:5.1f}  slowdown x{took / max(1, short):.2f}")
