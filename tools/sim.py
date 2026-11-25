"""Local Grocery Bot simulator for offline evaluation (not used by the bot itself).

Implements the published rules (PROTOCOL.md, how-to-play): ID-order moves, spawn
exemption, adjacent pickups, loading, +1 per item / +5 per order, truck cycle
docked -> leaving (1) -> away (N) -> arriving (1) -> docked. Orders and trip times
are drawn from the documented ranges; layouts come from tools/stores/*.json.

  python3 tools/sim.py validate RUN.jsonl [...]     # replay a recorded game, report mismatches
  python3 tools/sim.py run --store hard --seeds 1-50 [--bot bot.py] [--jobs 4]
"""

import argparse


_LAYOUT = None


def _nocoll_zone(c):
    """SIM_NOCOLL_ZONE (offline diagnosis): comma list of row1, cross, bottom, aisles; collisions are off there."""
    z = os.environ.get("SIM_NOCOLL_ZONE")
    if not z:
        return False
    y = c[1]
    k = "row1" if y == 1 else "cross" if y == 9 else "bottom" if y >= 15 else "aisles"
    zs = z.split(",")
    if y == 1 and ("row1load" in zs or "row1other" in zs):
        isload = any(list(c) in t["load_cells"] for t in _LAYOUT["trucks"]) if _LAYOUT else False
        return ("row1load" in zs and isload) or ("row1other" in zs and not isload)
    return k in zs
import copy
import json
import os
import random
import subprocess
import sys
import time
from collections import Counter
from concurrent.futures import ProcessPoolExecutor

HERE = os.path.dirname(os.path.abspath(__file__))
STORES = ["easy", "medium", "hard", "expert", "nightmare"]
ORDER_SIZE = {"easy": (3, 4), "medium": (3, 5), "hard": (3, 5), "expert": (4, 6), "nightmare": (4, 7)}
AWAY = {"easy": (6, 10), "medium": (7, 13), "hard": (7, 13), "expert": (12, 20), "nightmare": (15, 25)}
DELTA = {"move_up": (0, -1), "move_down": (0, 1), "move_left": (-1, 0), "move_right": (1, 0)}
CAPACITY = 3


def load_layout(store):
    with open(os.path.join(HERE, "stores", f"{store}.json")) as f:
        lay = json.load(f)
    if os.environ.get("SIM_BOTS"):  # offline experiments only: override the fleet size
        lay["bots"] = int(os.environ["SIM_BOTS"])
    global _LAYOUT
    _LAYOUT = lay
    return lay


class Engine:
    """Game state in protocol shape, advanced one round at a time."""

    def __init__(self, layout, seed=None, state=None, order_source=None):
        self.layout = layout
        self.store = layout["store"]
        self.rng = random.Random(seed)
        self.types = sorted({i["type"] for i in layout["items"]})
        g = layout["grid"]
        self.width, self.height = g["width"], g["height"]
        self.walls = {tuple(w) for w in g["walls"]}
        self.shelves = {tuple(i["position"]) for i in layout["items"]}
        self.items = {i["id"]: i for i in layout["items"]}
        self.spawn = tuple(layout["spawn"])
        # order_source(truck_id, round) -> (order dict, away rounds) overrides random draws (replays).
        self.order_source = order_source
        self.next_order = 0
        if state is not None:
            self.s = copy.deepcopy(state)
            self.next_order = 1 + max(
                (int(t["order"]["id"].split("_")[1]) for t in self.s["trucks"] if t["order"]), default=-1
            )
        else:
            self.s = {
                "type": "game_state",
                "round": 0,
                "max_rounds": layout["max_rounds"],
                "action_status": "ok",
                "grid": g,
                "bots": [{"id": i, "position": list(self.spawn), "inventory": []} for i in range(layout["bots"])],
                "items": layout["items"],
                "trucks": [
                    {
                        "id": t["id"],
                        "bay": t["bay"],
                        "load_cells": t["load_cells"],
                        "state": "docked",
                        "rounds_until_back": 0,
                        "order": self.new_order(),
                    }
                    for t in layout["trucks"]
                ],
                "score": 0,
                "orders_completed": 0,
                "total_orders": layout.get("total_orders_at_start", 50),
            }
        self.items_delivered = 0
        # SIM_PEEK (offline experiments only): pre-draw each truck's next order and show it as next_order.
        self.peek = bool(os.environ.get("SIM_PEEK")) and state is None
        if self.peek:
            for t in self.s["trucks"]:
                t["_peek"] = self.new_order()

    def new_order(self):
        lo, hi = ORDER_SIZE[self.store]
        n = self.rng.randint(lo, hi)
        order = {
            "id": f"order_{self.next_order}",
            "items_required": [self.rng.choice(self.types) for _ in range(n)],
            "items_delivered": [],
            "complete": False,
        }
        self.next_order += 1
        return order

    def done(self):
        return self.s["round"] >= self.s["max_rounds"]

    def step(self, actions):
        s = self.s
        per_bot = {}
        if isinstance(actions, list):
            for a in actions[: len(s["bots"])]:
                if not isinstance(a, dict):
                    continue
                b = a.get("bot")
                if isinstance(b, int) and 0 <= b < len(s["bots"]) and b not in per_bot:
                    per_bot[b] = a
        occupied = Counter(tuple(b["position"]) for b in s["bots"])
        closed = set()
        # SIM_NOCOLL_URGENT (offline diagnosis): bots holding an item a docked truck still needs ignore collisions.
        urgent = set()
        if os.environ.get("SIM_NOCOLL_URGENT"):
            need = Counter()
            for t in s["trucks"]:
                if t["state"] == "docked" and t["order"]:
                    need += Counter(t["order"]["items_required"]) - Counter(t["order"]["items_delivered"])
            urgent = {b["id"] for b in s["bots"] if any(need[x] > 0 for x in b["inventory"])}
        for bot in sorted(s["bots"], key=lambda b: b["id"]):
            a = per_bot.get(bot["id"])
            if not a:
                continue
            kind = a.get("action")
            pos = tuple(bot["position"])
            if kind in DELTA:
                dx, dy = DELTA[kind]
                nxt = (pos[0] + dx, pos[1] + dy)
                if not (0 <= nxt[0] < self.width and 0 <= nxt[1] < self.height):
                    continue
                if nxt in self.walls or nxt in self.shelves:
                    continue
                if occupied[nxt] and nxt != self.spawn and bot["id"] not in urgent and not os.environ.get("SIM_NOCOLL") and not (os.environ.get("SIM_NOCOLL_ROW") and nxt[1] == 1) and not _nocoll_zone(nxt):
                    continue
                occupied[pos] -= 1
                occupied[nxt] += 1
                bot["position"] = list(nxt)
            elif kind == "pick_up":
                item = self.items.get(a.get("item_id"))
                if item is None or len(bot["inventory"]) >= CAPACITY:
                    continue
                ix, iy = item["position"]
                if abs(ix - pos[0]) + abs(iy - pos[1]) != 1:
                    continue
                bot["inventory"].append(item["type"])
            elif kind in ("load", "drop_off"):
                truck = next((t for t in s["trucks"] if list(pos) in t["load_cells"]), None)
                if truck is None or truck["state"] != "docked" or truck["id"] in closed or not truck["order"]:
                    continue
                order = truck["order"]
                need = Counter(order["items_required"]) - Counter(order["items_delivered"])
                keep = []
                for typ in bot["inventory"]:
                    if need[typ] > 0:
                        need[typ] -= 1
                        order["items_delivered"].append(typ)
                        s["score"] += 1
                        self.items_delivered += 1
                    else:
                        keep.append(typ)
                bot["inventory"] = keep
                if not +need:
                    order["complete"] = True
                    s["score"] += 5
                    s["orders_completed"] += 1
                    closed.add(truck["id"])
        # Trucks advance after all bot actions.
        for t in s["trucks"]:
            if t["id"] in closed:
                if self.order_source:
                    nxt_order, away = self.order_source(t["id"], s["round"] + 1)
                else:
                    nxt_order, away = None, self.rng.randint(*AWAY[self.store])
                t["state"] = "leaving"
                t["rounds_until_back"] = away + 2
                t["_next"] = nxt_order
            elif t["state"] == "leaving":
                t["state"] = "away"
                t["rounds_until_back"] -= 1
                if self.peek:
                    t.pop("_next", None)
                    t["order"] = t["_peek"]
                    t["_peek"] = self.new_order()
                else:
                    t["order"] = t.pop("_next", None) or self.new_order()
                s["total_orders"] += 1
            elif t["state"] == "away":
                t["rounds_until_back"] -= 1
                if t["rounds_until_back"] == 1:
                    t["state"] = "arriving"
            elif t["state"] == "arriving":
                t["state"] = "docked"
                t["rounds_until_back"] = 0
        s["round"] += 1

    def observation(self):
        obs = copy.deepcopy(self.s)
        for t in obs["trucks"]:
            t.pop("_next", None)
            pk = t.pop("_peek", None)
            if self.peek:
                t["next_order"] = pk
        return obs


# ---------- validation against recorded runs ----------


def validate(path):
    lines = [json.loads(l) for l in open(path)]
    states = [d for d in lines if d.get("type") == "game_state"]
    acts = {d["round"]: d["actions"] for d in lines if d.get("type") == "actions"}
    size = {(12, 10): "easy", (16, 12): "medium", (22, 14): "hard", (28, 18): "expert", (30, 18): "nightmare"}
    store = size[(states[0]["grid"]["width"], states[0]["grid"]["height"])]
    by_round = {s["round"]: s for s in states}

    def source(truck_id, rnd):
        # The recorded state two rounds later shows the next order; rounds_until_back
        # one round later shows the drawn trip length.
        later = by_round.get(rnd + 1) or by_round.get(rnd)
        after = by_round.get(rnd)
        away = after["trucks"][truck_id]["rounds_until_back"] - 2 if after else 0
        order = copy.deepcopy(later["trucks"][truck_id]["order"]) if later else None
        return order, away

    eng = Engine(load_layout(store), state=states[0], order_source=source)
    mismatches = 0
    first = None
    for s_next in states[1:]:
        r = s_next["round"] - 1
        if eng.s["round"] != r:
            eng.s = copy.deepcopy(by_round[r])  # resync after a gap
        eng.step(acts.get(r, []))
        got = eng.observation()
        diff = compare(got, s_next)
        if diff:
            mismatches += 1
            if first is None:
                first = (s_next["round"], diff[:4])
            eng.s = copy.deepcopy(s_next)
    result = lines[-1] if lines[-1].get("type") == "result" else {}
    last = states[-1]["round"]
    if last in acts and eng.s["round"] == last:
        eng.step(acts[last])  # final round has no recorded state after it; compare with the result
    if result and result.get("score") != eng.s["score"]:
        mismatches += 1
        first = first or (last + 1, [f"final score {eng.s['score']} vs result {result.get('score')}"])
    print(f"{os.path.basename(path)} {store}: {len(states) - 1} rounds checked, {mismatches} mismatched"
          f"; recorded score {result.get('score', states[-1]['score'])}, sim score {eng.s['score']}")
    if first:
        print("   first mismatch at round", first[0], first[1])
    return mismatches


def compare(a, b):
    out = []
    for x, y in zip(a["bots"], b["bots"]):
        if x["position"] != y["position"]:
            out.append(f"bot {x['id']} pos {x['position']} vs {y['position']}")
        if x["inventory"] != y["inventory"]:
            out.append(f"bot {x['id']} inv {x['inventory']} vs {y['inventory']}")
    for x, y in zip(a["trucks"], b["trucks"]):
        for k in ("state", "rounds_until_back"):
            if x[k] != y[k]:
                out.append(f"truck {x['id']} {k} {x[k]} vs {y[k]}")
        if (x["order"] or {}).get("items_delivered") != (y["order"] or {}).get("items_delivered"):
            out.append(f"truck {x['id']} delivered {x['order'] and x['order']['items_delivered']} vs {y['order'] and y['order']['items_delivered']}")
        if (x["order"] or {}).get("id") != (y["order"] or {}).get("id"):
            out.append(f"truck {x['id']} order {(x['order'] or {}).get('id')} vs {(y['order'] or {}).get('id')}")
    for k in ("score", "orders_completed"):
        if a[k] != b[k]:
            out.append(f"{k} {a[k]} vs {b[k]}")
    return out


# ---------- running a bot process ----------


def play(store, seed, bot_cmd, timeout=2.0, latency=0.0):
    """latency: seconds the 'server' spends per round (ranked games are slower than the sim)."""
    eng = Engine(load_layout(store), seed=seed)
    g0 = time.perf_counter()
    proc = subprocess.Popen(bot_cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, bufsize=1)
    slow = errors = 0
    worst = 0.0
    try:
        proc.stdin.write(json.dumps({"type": "hello", "protocol_version": 1}) + "\n")
        proc.stdin.flush()
        ready = json.loads(proc.stdout.readline())
        assert ready.get("type") == "ready", ready
        status = "ok"
        while not eng.done():
            obs = eng.observation()
            obs["action_status"] = status
            t0 = time.perf_counter()
            proc.stdin.write(json.dumps(obs) + "\n")
            proc.stdin.flush()
            line = proc.stdout.readline()
            dt = time.perf_counter() - t0
            worst = max(worst, dt)
            try:
                reply = json.loads(line)
                ok = reply.get("round") == obs["round"] and isinstance(reply.get("actions"), list)
            except (json.JSONDecodeError, AttributeError):
                ok = False
            if dt > timeout:
                slow += 1
                status = "timeout"
                eng.step([])
            elif not ok:
                errors += 1
                status = "error"
                eng.step([])
            else:
                status = "ok"
                eng.step(reply["actions"])
            if latency:
                time.sleep(latency)
        proc.stdin.write(json.dumps({"type": "game_over", "score": eng.s["score"], "rounds_used": eng.s["round"],
                                     "items_delivered": eng.items_delivered, "orders_completed": eng.s["orders_completed"],
                                     "end_reason": "completed"}) + "\n")
        proc.stdin.close()
    finally:
        try:
            proc.wait(timeout=1)
        except subprocess.TimeoutExpired:
            proc.kill()
    return {"store": store, "seed": seed, "score": eng.s["score"], "orders": eng.s["orders_completed"],
            "timeouts": slow, "errors": errors, "worst_ms": round(worst * 1000, 1),
            "game_s": round(time.perf_counter() - g0, 1)}


def parse_seeds(text):
    out = []
    for part in text.split(","):
        if "-" in part:
            a, b = part.split("-")
            out.extend(range(int(a), int(b) + 1))
        else:
            out.append(int(part))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    sub = ap.add_subparsers(dest="cmd", required=True)
    v = sub.add_parser("validate")
    v.add_argument("runs", nargs="+")
    r = sub.add_parser("run")
    r.add_argument("--store", default="all")
    r.add_argument("--seeds", default="1-20")
    r.add_argument("--bot", default=os.path.join(HERE, "..", "bot.py"))
    r.add_argument("--jobs", type=int, default=os.cpu_count() or 2)
    r.add_argument("--json", action="store_true", help="print one JSON line per game")
    r.add_argument("--latency", type=float, default=0.0, help="simulated server seconds per round")
    args = ap.parse_args()

    if args.cmd == "validate":
        bad = sum(validate(p) for p in args.runs)
        sys.exit(1 if bad else 0)

    stores = STORES if args.store == "all" else args.store.split(",")
    seeds = parse_seeds(args.seeds)
    bot = os.path.abspath(args.bot)
    cmd = [sys.executable, "-u", bot] if bot.endswith(".py") else [bot]  # .py or an executable
    jobs = [(st, sd) for st in stores for sd in seeds]
    results = []
    with ProcessPoolExecutor(max_workers=args.jobs) as pool:
        for res in pool.map(play, [j[0] for j in jobs], [j[1] for j in jobs], [cmd] * len(jobs), [2.0] * len(jobs), [args.latency] * len(jobs)):
            results.append(res)
            if args.json:
                print(json.dumps(res), flush=True)
    out = sys.stderr if args.json else sys.stdout
    total = 0.0
    for st in stores:
        sc = [x["score"] for x in results if x["store"] == st]
        bad = sum(x["timeouts"] + x["errors"] for x in results if x["store"] == st)
        worst = max(x["worst_ms"] for x in results if x["store"] == st)
        mean = sum(sc) / len(sc)
        total += mean
        print(f"{st:10s} n={len(sc):3d} mean={mean:7.1f} min={min(sc):4d} max={max(sc):4d} timeouts/errors={bad} worst_reply={worst}ms", file=out)
    if len(stores) > 1:
        print(f"SUM of means {total:.1f}", file=out)


if __name__ == "__main__":
    main()
