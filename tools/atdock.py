"""At each docking: where are the bots carrying that truck's items, and how long until they load?

  python3 tools/atdock.py STORE SEED
"""
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bot  # noqa: E402
import sim  # noqa: E402

store, seed = sys.argv[1], int(sys.argv[2])
eng = sim.Engine(sim.load_layout(store), seed=seed)
brain = bot.Brain()
watch = {}  # (truck, order id) -> {"dock": round, "carriers": {bid: dist}}
done = []
prev_state = {}
while not eng.done():
    obs = eng.observation()
    acts = brain.decide(obs)
    st = brain.store
    r = obs["round"]
    for t in obs["trucks"]:
        key = (t["id"], t["order"]["id"] if t["order"] else None)
        if t["state"] == "docked" and prev_state.get(t["id"]) != "docked" and r > 20:
            need = Counter(t["order"]["items_required"]) - Counter(t["order"]["items_delivered"])
            carriers = {}
            for b in obs["bots"]:
                c = brain.held_pref.get(b["id"], Counter())
                n = sum(v for (ty, tr), v in c.items() if tr == t["id"])
                if n:
                    carriers[b["id"]] = (st.d_load(tuple(b["position"]), t["id"])[0], n)
            planned = sum(1 for p in sum(brain.plans.values(), []) if p[2] == t["id"])
            watch[key] = {"dock": r, "need": sum(need.values()), "carriers": carriers, "planned": planned}
        if t["state"] == "leaving" and key in watch:
            w = watch.pop(key)
            done.append((r - w["dock"], w))
        prev_state[t["id"]] = t["state"]
    eng.step(acts)
waits = sorted(x[0] for x in done)
print(f"{store} seed {seed}: score {eng.s['score']}, {len(done)} orders after round 20, dock->done median {waits[len(waits)//2]}")
carried = sum(sum(n for _d, n in w["carriers"].values()) for _, w in done)
need = sum(w["need"] for _, w in done)
planned = sum(w["planned"] for _, w in done)
dists = sorted(d for _, w in done for d, _n in w["carriers"].values())
print(f"at docking: {carried}/{need} units carried by committed bots, {planned} planned pickups, {need - carried - planned} unassigned")
print(f"carrier distance to bay at docking: median {dists[len(dists)//2]}, 75th pct {dists[3*len(dists)//4]}, max {dists[-1]}")
for w8, w in sorted(done, key=lambda x: -x[0])[:5]:
    print(f"  waited {w8}: need {w['need']}, carriers (dist, units) {sorted(w['carriers'].values())}, planned {w['planned']}")
