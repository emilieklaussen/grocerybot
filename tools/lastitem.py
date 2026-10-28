"""Why do docked trucks wait? For each completed order, find the last unit loaded and
when its carrier picked it up, relative to the truck docking.

  python3 tools/lastitem.py STORE SEED [SEED...]
"""
import os
import sys
from collections import Counter

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), ".."))
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bot  # noqa: E402
import sim  # noqa: E402

store = sys.argv[1]
rows = []
for seed in map(int, sys.argv[2:]):
    eng = sim.Engine(sim.load_layout(store), seed=seed)
    brain = bot.Brain()
    docked_at, known_at, last_pick = {}, {}, {}
    prev_inv = {}
    while not eng.done():
        obs = eng.observation()
        r = obs["round"]
        for t in obs["trucks"]:
            o = t["order"]
            if o and o["id"] not in known_at and t["state"] != "leaving":
                known_at[o["id"]] = r
            if t["state"] == "docked" and o and o["id"] not in docked_at:
                docked_at[o["id"]] = r
        for b in obs["bots"]:
            inv = b["inventory"]
            if len(inv) > len(prev_inv.get(b["id"], [])):
                last_pick.setdefault(b["id"], []).append((r, inv[-1]))
            prev_inv[b["id"]] = list(inv)
        before = {t["id"]: (t["order"]["id"], len(t["order"]["items_delivered"])) for t in obs["trucks"] if t["order"]}
        acts = brain.decide(obs)
        carriers = {b["id"]: list(b["inventory"]) for b in obs["bots"]}
        eng.step(acts)
        for t in eng.s["trucks"]:
            o = t["order"]
            if t["state"] == "leaving" and o and o["complete"]:
                oid = o["id"]
                last_type = o["items_delivered"][-1]
                loader = next((a["bot"] for a in acts if a.get("action") in ("load", "drop_off")
                               and list(eng.s["bots"][a["bot"]]["position"]) in t["load_cells"]), None)
                picks = [pr for pr, ty in last_pick.get(loader, []) if ty == last_type]
                pick_r = picks[-1] if picks else None
                rows.append((r + 1 - docked_at[oid], (pick_r - docked_at[oid]) if pick_r is not None else None,
                             docked_at[oid] - known_at[oid], len(o["items_required"])))
waits = sorted(w for w, *_ in rows)
print(f"{store}: {len(rows)} orders, dock->done median {waits[len(waits)//2]} mean {sum(waits)/len(waits):.1f}")
late = [p for w, p, k, n in rows if p is not None]
print(f"last unit picked after docking in {sum(1 for p in late if p > 0)}/{len(late)} orders; "
      f"median pick offset {sorted(late)[len(late)//2]} rounds")
print(f"order known before docking: median {sorted(k for _, _, k, _ in rows)[len(rows)//2]} rounds")
