"""Play one simulator game per store with bot.py and dump compact replays as JSON."""
import json, subprocess, sys, time
sys.path.insert(0, "/home/user/grocerybot/tools")
from sim import Engine, load_layout

BOT = ["python3", "/home/user/grocerybot/bot.py"]
import os
ACT = {"move_up": "u", "move_down": "d", "move_left": "l", "move_right": "r", "pick_up": "p", "load": "L", "drop_off": "L", "wait": "w"}

def record(store, seed, bot=None, env=None):
    lay = load_layout(store)
    eng = Engine(lay, seed=seed)
    types = sorted({i["type"] for i in lay["items"]})
    tix = {t: k for k, t in enumerate(types)}
    proc = subprocess.Popen(bot or BOT, env={**os.environ, **(env or {})}, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=(open(os.environ["REC_ERR"], "w") if os.environ.get("REC_ERR") else subprocess.DEVNULL), text=True, bufsize=1)
    proc.stdin.write(json.dumps({"type": "hello", "protocol_version": 1}) + "\n"); proc.stdin.flush()
    json.loads(proc.stdout.readline())
    frames = []
    def snap(acts):
        s = eng.s
        return {
            "b": [[b["position"][0], b["position"][1], [tix[t] for t in b["inventory"]], acts.get(b["id"], "w")] for b in s["bots"]],
            "t": [[t["state"][0], t["rounds_until_back"],
                   [tix[x] for x in (t["order"] or {}).get("items_required", [])],
                   [tix[x] for x in (t["order"] or {}).get("items_delivered", [])]] for t in s["trucks"]],
            "s": s["score"], "o": s["orders_completed"],
        }
    while not eng.done():
        obs = eng.observation(); obs["action_status"] = "ok"
        proc.stdin.write(json.dumps(obs) + "\n"); proc.stdin.flush()
        reply = json.loads(proc.stdout.readline())
        acts = {a["bot"]: ACT.get(a.get("action"), "w") for a in reply["actions"] if isinstance(a, dict)}
        frames.append(snap(acts))   # state before acting + chosen actions
        eng.step(reply["actions"])
    frames.append(snap({}))
    proc.stdin.close(); proc.wait()
    g = lay["grid"]
    return {
        "store": store, "seed": seed, "w": g["width"], "h": g["height"], "walls": g["walls"],
        "items": [[i["position"][0], i["position"][1], tix[i["type"]]] for i in lay["items"]],
        "types": types, "spawn": lay["spawn"],
        "trucks": [{"bay": t["bay"], "cells": t["load_cells"]} for t in lay["trucks"]],
        "frames": frames, "score": eng.s["score"], "orders": eng.s["orders_completed"], "delivered": eng.items_delivered,
    }

def segments(lay):
    g = lay["grid"]; W, H = g["width"], g["height"]
    blocked = {tuple(w) for w in g["walls"]} | {tuple(i["position"]) for i in lay["items"]}
    walk = {(x, y) for x in range(W) for y in range(H) if (x, y) not in blocked}
    rows = {i["position"][1] for i in lay["items"]}
    acc = set()
    for i in lay["items"]:
        x, y = i["position"]
        for c in ((x+1, y), (x-1, y), (x, y+1), (x, y-1)):
            if c in walk and c[1] in rows: acc.add(c)
    seen, segs = set(), []
    for c0 in sorted(acc, key=lambda c: c[1]*W + c[0]):
        if c0 in seen: continue
        comp, q = [], [c0]; seen.add(c0)
        while q:
            c = q.pop(); comp.append(c)
            for d in ((0,-1),(0,1),(-1,0),(1,0)):
                n = (c[0]+d[0], c[1]+d[1])
                if n in acc and n not in seen: seen.add(n); q.append(n)
        segs.append(sorted(comp))
    segs.sort(key=lambda s: min(s))
    return segs

if __name__ == "__main__":
    out = json.load(open(sys.argv[1]))
    lay = load_layout("nightmare")
    rec = record("nightmare", 3, ["/home/user/grocerybot/rust/target/release/grocerybot"], {"GB_ZONE_PARK": "1", "GB_TRUCK_W": "3"})
    nb, nt = len(rec["frames"][0]["b"]), len(rec["trucks"])
    segs = segments(lay)
    rec["home"] = [i % nt for i in range(nb)]
    rec["zone"] = [i % len(segs) for i in range(nb)]
    rec["segs"] = segs
    out["zones"] = rec
    print("zones", rec["score"], rec["orders"], len(segs), file=sys.stderr)
    json.dump(out, open(sys.argv[1], "w"), separators=(",", ":"))
