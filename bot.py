"""Grocery Bot: greedy job assignment plus prioritized space-time A*.

Stdout carries protocol JSON only; diagnostics go to stderr.
Uses only the public game_state; keeps per-game memory between rounds.
"""

import heapq
import json
import os
import random
import sys
import time
from collections import Counter, deque
from itertools import permutations



def _tune(name, default):
    """Tuning knob; GB_<NAME> in the environment overrides it for offline experiments."""
    return type(default)(os.environ.get("GB_" + name, default))


CAPACITY = 3
HORIZON = _tune("HORIZON", 18)
ROUND_BUDGET = 0.9  # seconds of planning before remaining bots just wait
MAX_EXPANSIONS = _tune("EXPANSIONS", 4000)
STAGE_MARGIN = _tune("MARGIN", 14)  # head from staging to the bay this many rounds before the truck is back
STAGE_CELLS = _tune("STAGE_CELLS", 12)  # staging cells kept per truck
ROW_TAX = _tune("ROW_TAX", 0.5)  # extra cost per bay-row cell passed through on the way elsewhere
GUIDE_AISLE = _tune("GUIDE_AISLE", 0.0)  # guidance weights (see Store.build_guidance)
GUIDE_LANE = _tune("GUIDE_LANE", 0.0)
GUIDE_ROW = _tune("GUIDE_ROW", 0.0)
GUIDE_FLIP = _tune("GUIDE_FLIP", 0)
MOVER = _tune("MOVER", "astar")  # "astar" (windowed space-time A*) or "pibt"
ASSIGN = _tune("ASSIGN", "regret")  # "regret" (RegretAssigner) or "rate" (greedy points-per-round jobs)
ASSIGN_BUDGET = _tune("ASSIGN_BUDGET", 0.15)  # seconds per round for regret insertion + LNS
CENTRAL_PARK = 0  # idle bots wait at central cells (set per store in configure)
PP_TRIES = _tune("PP_TRIES", 4)  # extra randomized priority orders per round
PP_MIN_BOTS = _tune("PP_MIN_BOTS", 20)  # Nightmare only until tested elsewhere
PP_BUDGET = _tune("PP_BUDGET", 0.35)  # stop trying orders after this many seconds in the round
RANK_W = {0: 4.0, 1: 2.0, 2: 1.5, 3: 0.5, 4: 0.2}  # weight of each role in the joint plan cost
MULTI_SOLO = _tune("MULTI_SOLO", 3)  # per-bot lookahead planner for fleets up to this size
DEDICATED = _tune("DEDICATED", 1)  # with MULTI_SOLO: each bot serves one truck only
SOLO = _tune("SOLO", 1)  # exact lookahead planner on one-bot stores
STOCK = _tune("STOCK", 0)  # max stocked items per idle bot (0 = off)
STOCK_PER_TYPE = _tune("STOCK_PER_TYPE", 1)  # fleet-wide stock target per item type
REGRET_MIN_BOTS = _tune("REGRET_MIN_BOTS", 3)  # Easy (1 bot) keeps the rate assigner: no gain there
GAME_LIMIT = 120.0
BIG_BUDGET = 1.0  # planning-time multiplier (set per store in configure)
BASE_BUDGETS = (ASSIGN_BUDGET, PP_BUDGET, PP_TRIES)
CLOSE_W = 0.0  # weight on delays at trucks a job would close (set per store below)
FILL = 1.0  # add a pickup while the job's rate stays above FILL x the current rate


def configure(bot_count: int) -> None:
    """Per-store settings, keyed by fleet size (each store has a fixed fleet).
    Tuned on the local simulator; see NOTES.md."""
    global CLOSE_W, FILL, CENTRAL_PARK, GAME_LIMIT, BIG_BUDGET
    CLOSE_W = _tune("CLOSE_W", 1.0 if bot_count >= 10 else 0.0)
    FILL = _tune("FILL", 0.75 if bot_count == 1 else 1.0)
    CENTRAL_PARK = _tune("CENTRAL_PARK", 1 if bot_count >= 10 else 0)
    GAME_LIMIT = 300.0 if bot_count >= 20 else 120.0  # total seconds per game
    # Nightmare uses ~80 s of its 300 s at the base budgets; 2.5x planning time gave
    # +20 in the simulator, while the game-time guard in decide() keeps it inside the limit.
    BIG_BUDGET = _tune("BIG_BUDGET", 2.5 if bot_count >= 20 else 1.0)


MOVES = {(0, -1): "move_up", (0, 1): "move_down", (-1, 0): "move_left", (1, 0): "move_right"}
INF = float("inf")


def log(*args) -> None:
    print(*args, file=sys.stderr, flush=True)


class Store:
    """Static layout: walkable cells, shelf access cells, cached BFS distances."""

    def __init__(self, state: dict):
        grid = state["grid"]
        self.width, self.height = grid["width"], grid["height"]
        blocked = {tuple(w) for w in grid["walls"]} | {tuple(i["position"]) for i in state["items"]}
        self.walk = {
            (x, y) for x in range(self.width) for y in range(self.height) if (x, y) not in blocked
        }
        self.nbrs = {
            c: [(c[0] + dx, c[1] + dy) for dx, dy in MOVES if (c[0] + dx, c[1] + dy) in self.walk]
            for c in self.walk
        }
        self.access = {}
        self.items_by_type: dict[str, list[str]] = {}
        for item in state["items"]:
            x, y = item["position"]
            cells = [c for c in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)) if c in self.walk]
            if cells:
                self.access[item["id"]] = cells
                self.items_by_type.setdefault(item["type"], []).append(item["id"])
        self.load_cells = {t["id"]: [tuple(c) for c in t["load_cells"]] for t in state["trucks"]}
        self.all_load_cells = {c for cells in self.load_cells.values() for c in cells}
        self.spawn = tuple(state["bots"][0]["position"]) if state["round"] == 0 else None
        # Parking keeps idle bots off the bay row and the row in front of it.
        load_rows = {c[1] for c in self.all_load_cells}
        near = load_rows | {y + 1 for y in load_rows} | {y - 1 for y in load_rows}
        access_cells = {c for cells in self.access.values() for c in cells}
        self.parking = {c for c in self.walk if c[1] not in near and c not in access_cells}
        if len(self.parking) < len(state["bots"]) + 4:
            self.parking = {c for c in self.walk if c[1] not in near} or set(self.walk)
        self.load_row = {c for c in self.walk if c[1] in load_rows}
        # Idle bots wait centrally: the parking cells with the smallest mean distance to
        # every shelf-side cell, so the next pickup is close wherever it is (idle-vehicle
        # positioning toward expected demand; Ichoua, Gendreau & Potvin, Transp. Sci. 2006).
        access_all = sorted({c for cells in self.access.values() for c in cells})
        sample = access_all[:: max(1, len(access_all) // 40)]
        dists = [self.bfs([a]) for a in sample]
        # Not the outermost columns: idle bots there sit far from half the shelves.
        xs = [c[0] for c in self.walk]
        inner = [c for c in self.parking if min(xs) + 1 < c[0] < max(xs) - 1] or list(self.parking)
        central = sorted(inner, key=lambda c: sum(d.get(c, 99) for d in dists))
        self.central_park = set(central[: max(4, 2 * len(state["bots"]))])
        # Where stocked bots wait: the parking cells nearest any bay.
        to_bays = self.bfs(list(self.all_load_cells))
        ranked = sorted((c for c in self.parking if c in to_bays), key=lambda c: to_bays[c])
        self.stock_park = set(ranked[: max(4, 2 * len(state["bots"]))])
        self.guide = self.build_guidance(load_rows)
        # Staging: the parking cells closest to each truck's load cells.
        self.staging = {}
        for tid, cells in self.load_cells.items():
            dist = self.bfs(cells)
            ranked = sorted((c for c in self.parking if c in dist), key=lambda c: dist[c])
            self.staging[tid] = set(ranked[:STAGE_CELLS])
        self._dist: dict = {}
        self._dist_set: dict = {}

    def build_guidance(self, skip_rows) -> dict:
        """Guidance graph: extra cost for moving against a lane's direction.

        After Zhang et al., "Guidance Graph Optimization for Lifelong Multi-Agent Path
        Finding" (IJCAI 2024): direction-dependent edge weights steer traffic into lanes
        and are tuned offline per map (here: per store, in tools/sim.py).
        - 1-wide vertical aisles alternate direction, aisle by aisle (GUIDE_AISLE).
        - 2-wide vertical aisles use keep-right lanes: east lane up, west lane down (GUIDE_LANE).
        - Pairs of open rows use keep-right lanes: south row east, north row west (GUIDE_ROW).
        Weights are >= 0, so plain BFS distance stays an admissible A* heuristic.
        """
        guide = {}
        w = self.walk

        def add(c, d, cost):
            n = (c[0] + d[0], c[1] + d[1])
            if cost and n in w:
                guide[(c, n)] = guide.get((c, n), 0.0) + cost

        narrow_cols = sorted({c[0] for c in w if (c[0] - 1, c[1]) not in w and (c[0] + 1, c[1]) not in w
                              and c[1] not in skip_rows})
        for c in w:
            if c[1] in skip_rows:
                continue
            left, right = (c[0] - 1, c[1]) in w, (c[0] + 1, c[1]) in w
            if not left and not right and GUIDE_AISLE:
                up = (narrow_cols.index(c[0]) + GUIDE_FLIP) % 2 == 0
                add(c, (0, 1) if up else (0, -1), GUIDE_AISLE)  # moving against: down if lane goes up
            elif right != left and GUIDE_LANE:
                # Two-wide aisle: the column with an open cell to its east is the west lane.
                west_lane = right and (c[0] + 2, c[1]) not in w
                east_lane = left and (c[0] - 2, c[1]) not in w
                if west_lane:
                    add(c, (0, -1), GUIDE_LANE)  # west lane runs down
                elif east_lane:
                    add(c, (0, 1), GUIDE_LANE)  # east lane runs up
            if GUIDE_ROW:
                above, below = (c[0], c[1] - 1) in w, (c[0], c[1] + 1) in w
                if below and not above:
                    add(c, (1, 0), GUIDE_ROW)  # north row of a pair runs west
                elif above and not below:
                    add(c, (-1, 0), GUIDE_ROW)  # south row runs east
        return guide

    def bfs(self, sources) -> dict:
        dist = {s: 0 for s in sources}
        queue = deque(sources)
        while queue:
            c = queue.popleft()
            d = dist[c] + 1
            for n in self.nbrs[c]:
                if n not in dist:
                    dist[n] = d
                    queue.append(n)
        return dist

    def dist_from(self, cell) -> dict:
        d = self._dist.get(cell)
        if d is None:
            d = self._dist[cell] = self.bfs([cell])
        return d

    def d(self, a, b) -> float:
        return self.dist_from(a).get(b, INF)

    def dist_to_set(self, goals: frozenset) -> dict:
        d = self._dist_set.get(goals)
        if d is None:
            if len(self._dist_set) > 5000:
                self._dist_set.clear()
            d = self._dist_set[goals] = self.bfs(list(goals))
        return d

    def d_load(self, cell, truck_id):
        """Distance to the nearest load cell of a truck, and that cell."""
        best, best_cell = INF, None
        dist = self.dist_from(cell)
        for lc in self.load_cells[truck_id]:
            v = dist.get(lc, INF)
            if v < best:
                best, best_cell = v, lc
        return best, best_cell


class Reservations:
    """Who is where at each future step, and who steps into which cell when.

    Moves resolve in bot ID order, so a bot can follow a lower-ID bot into the
    cell it just left, but not a higher-ID one, and a lower-ID bot cannot step
    into a cell a higher-ID bot is still standing in.
    """

    def __init__(self, spawn):
        self.spawn = spawn
        self.occ: dict = {}  # (cell, t) -> bot id
        self.enter: dict = {}  # (cell, t) -> id of the bot stepping into cell at t + 1

    def can_be(self, me, c, t):
        if c == self.spawn:
            return True
        o = self.occ.get((c, t))
        if o is not None and o != me:
            return False
        e = self.enter.get((c, t))
        return e is None or e > me  # a lower-ID mover would find me still here

    def can_arrive(self, me, n, t):
        """Step into n at time t (from another cell)."""
        if n == self.spawn:
            return True
        o = self.occ.get((n, t - 1))
        return o is None or o < me  # a higher-ID bot there moves after me

    def add(self, me, path, hold, horizon):
        for t, c in enumerate(path):
            self.occ[(c, t)] = me
            if t and c != path[t - 1]:
                self.enter[(c, t - 1)] = me
        end = len(path) - 1
        for t in range(end + 1, min(end + hold, horizon + 2) + 1):
            self.occ[(path[end], t)] = me


class RegretAssigner:
    """Item-to-bot assignment by regret-based marginal-cost insertion plus a little LNS.

    After Chen, Alonso-Mora, Bai, Harabor & Stuckey, "Integrated Task Assignment and Path
    Planning for Capacitated Multi-Agent Pickup and Delivery", IEEE RA-L 2021
    (arXiv:2110.14891). A bot's route is a sequence of stops: pick (an item type for a
    truck) and load (a truck). Each open unit is inserted with its pickup at one position
    and, if the route has no later stop at its truck, a load stop at another, keeping the
    3-item capacity at every stop. The unit with the largest regret (second-best minus best
    insertion cost) goes first; destroy-and-repair rounds then keep improvements.

    Objective (ours): sum over trucks of the round its last unit arrives, + ARRIVAL_W x
    every load arrival, + UNASSIGNED per open unit. Last round's routes are the start.
    """

    UNASSIGNED = 400.0
    ARRIVAL_W = 0.1
    NEAREST = 6  # bots considered per unit

    def __init__(self, store, ready, rng):
        self.st = store
        self.ready = ready
        self.rng = rng
        self._cache = {}

    # A route is a tuple of stops: ("P", typ, truck, item_id, cell) or ("L", truck).

    def route(self, bid, stops):
        """(arrival per truck, sum of arrivals); INF sum if capacity or order is violated."""
        key = (bid, stops)
        hit = self._cache.get(key)
        if hit is not None:
            return hit
        st, ready = self.st, self.ready
        t, cur = 0, self.pos[bid]
        load = self.base_load[bid]
        aboard = Counter(self.held[bid])
        arr, total = {}, 0
        ok = True
        for stop in stops:
            if stop[0] == "P":
                t += st.d(cur, stop[4]) + 1
                cur = stop[4]
                load += 1
                aboard[stop[2]] += 1
                if load > CAPACITY:
                    ok = False
                    break
            else:
                tr = stop[1]
                dd, lc = st.d_load(cur, tr)
                if lc is None:
                    ok = False
                    break
                t = max(t + dd, ready[tr]) + 1
                cur = lc
                load -= aboard.pop(tr, 0)
                arr[tr] = t
                total += t
        if ok and any(n > 0 for n in aboard.values()):
            ok = False  # something picked is never delivered
        res = (arr, total if ok else INF)
        self._cache[key] = res
        return res

    def initial(self, bid):
        """Load stops for carried items, in the order that minimises total arrival time."""
        trucks = list(self.held[bid])
        if not trucks:
            return ()
        best, best_stops = INF, ()
        orders = permutations(trucks) if len(trucks) <= 3 else [tuple(sorted(trucks, key=lambda tr: self.ready[tr]))]
        for order in orders:
            stops = tuple(("L", tr) for tr in order)
            total = self.route(bid, stops)[1]
            if total < best:
                best, best_stops = total, stops
        return best_stops

    def pick_cell(self, typ, prev, nxt, truck):
        st = self.st
        best, choice = INF, None
        dprev = st.dist_from(prev)
        for item_id in st.items_by_type.get(typ, ()):
            for cell in st.access[item_id]:
                a = dprev.get(cell, INF)
                b = st.d(cell, nxt) if nxt is not None else st.d_load(cell, truck)[0]
                if a + b < best:
                    best, choice = a + b, (item_id, cell)
        return choice

    def stop_cell(self, bid, stops, i):
        """Where the bot is just before stop i (its position, or the previous stop's cell)."""
        if i == 0:
            return self.pos[bid]
        prev = stops[i - 1]
        if prev[0] == "P":
            return prev[4]
        return self.st.load_cells[prev[1]][0]

    def objective_delta(self, bid, new_stops):
        old_arr, old_sum = self.route(bid, self.routes[bid])
        new_arr, new_sum = self.route(bid, new_stops)
        if new_sum == INF:
            return INF
        delta = self.ARRIVAL_W * (new_sum - old_sum)
        for tr in set(old_arr) | set(new_arr):
            others = max((a for b, a in self.arrivals.get(tr, {}).items() if b != bid), default=0)
            delta += max(others, new_arr.get(tr, 0)) - max(others, old_arr.get(tr, 0))
        return delta

    def insertions(self, bid, unit):
        tr, typ = unit
        stops = self.routes[bid]
        n = len(stops)
        last_load = max((i for i, s in enumerate(stops) if s[0] == "L" and s[1] == tr), default=-1)
        for q1 in range(n + 1):
            prev = self.stop_cell(bid, stops, q1)
            if q1 <= last_load:
                nxt_stop = stops[q1]
                nxt = nxt_stop[4] if nxt_stop[0] == "P" else self.st.load_cells[nxt_stop[1]][0]
                choice = self.pick_cell(typ, prev, nxt, tr)
                if choice:
                    yield stops[:q1] + (("P", typ, tr, choice[0], choice[1]),) + stops[q1:]
            else:
                nxt = None
                if q1 < n:
                    s2 = stops[q1]
                    nxt = s2[4] if s2[0] == "P" else self.st.load_cells[s2[1]][0]
                choice = self.pick_cell(typ, prev, nxt, tr)
                if not choice:
                    continue
                with_pick = stops[:q1] + (("P", typ, tr, choice[0], choice[1]),) + stops[q1:]
                if last_load >= 0:  # existing load stop is earlier: drop it, add a new one later
                    with_pick = with_pick[:last_load] + with_pick[last_load + 1:]
                    base = q1  # pick moved one step left
                else:
                    base = q1 + 1
                for q2 in range(base, len(with_pick) + 1):
                    yield with_pick[:q2] + (("L", tr),) + with_pick[q2:]

    def best_insertions(self, unit):
        """Best and second-best (delta, bid, new_route) over the nearest bots with room."""
        tr, typ = unit
        st = self.st
        to_type = self.type_dist.get(typ)
        if to_type is None:
            cells = frozenset(c for i in st.items_by_type.get(typ, ()) for c in st.access[i])
            to_type = self.type_dist[typ] = st.dist_to_set(cells) if cells else {}
        cands = [b for b in self.bids if self.room[b] > sum(1 for s in self.routes[b] if s[0] == "P")]
        cands.sort(key=lambda b: to_type.get(self.pos[b], INF))
        best = second = (INF, None, None)
        for bid in cands[: self.NEAREST]:
            mine = INF, None
            for new in self.insertions(bid, unit):
                d = self.objective_delta(bid, new)
                if d < mine[0]:
                    mine = (d, new)
            if mine[1] is None:
                continue
            if mine[0] < best[0]:
                second = best
                best = (mine[0], bid, mine[1])
            elif mine[0] < second[0]:
                second = (mine[0], bid, mine[1])
        return best, second

    def commit(self, bid, stops):
        old_arr, _ = self.route(bid, self.routes.get(bid, ()))
        for tr in old_arr:
            self.arrivals.get(tr, {}).pop(bid, None)
        self.routes[bid] = stops
        new_arr, _ = self.route(bid, stops)
        for tr, a in new_arr.items():
            self.arrivals.setdefault(tr, {})[bid] = a

    def repair(self, units, deadline):
        units = list(units)
        while units and time.monotonic() < deadline:
            scored = []
            for u in units:
                best, second = self.best_insertions(u)
                if best[1] is None:
                    continue
                regret = (second[0] - best[0]) if second[1] is not None else 1e6
                scored.append((regret, -best[0], u, best))
            if not scored:
                break
            scored.sort(key=lambda x: (x[0], x[1]), reverse=True)
            _regret, _neg, u, best = scored[0]
            if best[0] == INF:
                break
            self.commit(best[1], best[2])
            units.remove(u)
        return units

    def total(self):
        j = sum(max(a.values()) for a in self.arrivals.values() if a)
        j += self.ARRIVAL_W * sum(self.route(b, self.routes[b])[1] for b in self.bids)
        return j + self.UNASSIGNED * len(self.open)

    def remove_pick(self, bid, i):
        """Drop pick stop i; also drop that truck's load stop if nothing else needs it."""
        stops = self.routes[bid]
        tr = stops[i][2]
        stops = stops[:i] + stops[i + 1:]
        still = self.held[bid].get(tr, 0) or any(s[0] == "P" and s[2] == tr for s in stops)
        if not still:
            stops = tuple(s for s in stops if not (s[0] == "L" and s[1] == tr))
        self.commit(bid, stops)

    def assign(self, bots, pos, inv, held, remaining, prev_routes, deadline):
        st = self.st
        self.pos = pos
        self.held = {b["id"]: +held[b["id"]] for b in bots}
        self.bids = [b["id"] for b in bots]
        self.base_load = {b: len(inv[b]) for b in self.bids}
        self.room = {b: CAPACITY - len(inv[b]) for b in self.bids}
        self.type_dist = {}
        self.routes = {}
        self.arrivals = {}
        left = {t: Counter({k: v for k, v in c.items() if v > 0}) for t, c in remaining.items()}
        for b in self.bids:
            # Warm start: last round's stops that still make sense, else fresh load stops.
            kept, picks = [], 0
            for stop in prev_routes.get(b, ()):
                if stop[0] == "P":
                    if picks < self.room[b] and left.get(stop[2], Counter())[stop[1]] > 0 and stop[3] in st.access:
                        left[stop[2]][stop[1]] -= 1
                        cell = min(st.access[stop[3]], key=lambda c: st.d(pos[b], c))
                        kept.append(("P", stop[1], stop[2], stop[3], cell))
                        picks += 1
                elif stop[1] in self.held[b] or any(s[0] == "P" and s[2] == stop[1] for s in kept):
                    if ("L", stop[1]) not in kept:
                        kept.append(stop)
            for tr in self.held[b]:
                if ("L", tr) not in kept:
                    kept.append(("L", tr))
            for s in [s for s in kept if s[0] == "P"]:
                if ("L", s[2]) not in kept[kept.index(s):]:
                    kept.append(("L", s[2]))
            stops = tuple(kept)
            if self.route(b, stops)[1] == INF:
                # Previous order no longer valid: rebuild loads, drop kept picks.
                for s in kept:
                    if s[0] == "P":
                        left[s[2]][s[1]] += 1
                stops = self.initial(b)
            elif not prev_routes.get(b):
                stops = self.initial(b) if not any(s[0] == "P" for s in stops) else stops
            self.commit(b, stops)
        units = [(tr, typ) for tr, c in left.items() for typ, n in c.items() for _ in range(n)]
        self.open = self.repair(units, deadline)
        score = self.total()
        while time.monotonic() < deadline - 0.002:
            planned = [(b, i) for b in self.bids for i, s in enumerate(self.routes[b]) if s[0] == "P"]
            if len(planned) < 2:
                break
            saved = (dict(self.routes), {t: dict(a) for t, a in self.arrivals.items()}, list(self.open))
            chosen = self.rng.sample(planned, min(len(planned), 3))
            removed = []
            for b, i in sorted(chosen, key=lambda x: -x[1]):
                s = self.routes[b][i]
                removed.append((s[2], s[1]))
                self.remove_pick(b, i)
            self.open = self.repair(removed + self.open, deadline)
            new_score = self.total()
            if new_score < score - 1e-9:
                score = new_score
            else:
                self.routes, self.arrivals, self.open = saved
        return self.routes


DOCK_C = float(os.environ.get("GB_DOCK_C", "0"))


class SoloPlanner:
    """Exact lookahead for a one-bot store (Easy).

    Depth-first search over the next few stops (pick an item type at a specific shelf-side
    cell, or load at a truck), using the known orders of every truck, including orders shown
    while a truck is away. Each sequence is scored by points per round. Shelf-side cells
    that reach two products at once (e.g. Easy's middle aisle) are first-class choices.
    The first stop of the best sequence is executed; the search is redone every round.
    """

    DEPTH = 5
    CELLS_PER_TYPE = 3

    def __init__(self, store):
        self.st = store
        # cell -> {type: item_id} reachable from that cell
        self.reach = {}
        for item_id, cells in store.access.items():
            typ = next(t for t, ids in store.items_by_type.items() if item_id in ids)
            for c in cells:
                self.reach.setdefault(c, {})[typ] = item_id

    def plan(self, pos, inv, need, ready, docked):
        st = self.st
        best = [(-INF, None)]
        trucks = list(need)
        dock_c = DOCK_C
        done_at = {}

        def rec(cur, t, inv, need, points, depth, first):
            if t > 0 and points > 0:
                score = points
                if dock_c:
                    # Each round a truck stands docked with its order unfinished costs dock_c.
                    for tr in trucks:
                        start = ready[tr]
                        end = done_at.get(tr, t)
                        if end > start:
                            score -= dock_c * (end - start)
                rate = score / t
                if rate > best[0][0]:
                    best[0] = (rate, first)
            if depth == 0:
                return
            wanted = Counter()
            for tr in trucks:
                wanted |= need[tr]
            wanted -= Counter(inv)
            # Load stops.
            for tr in trucks:
                hit = Counter(inv) & need[tr]
                if not hit:
                    continue
                dd, lc = st.d_load(cur, tr)
                if lc is None:
                    continue
                arrive = max(t + dd, ready[tr]) + 1
                n = sum(hit.values())
                left = need[tr] - hit
                gain = n + (5 if not left else 0)
                new_inv = list((Counter(inv) - hit).elements())
                new_need = dict(need)
                new_need[tr] = left
                if not left:
                    done_at[tr] = arrive
                rec(lc, arrive, new_inv, new_need, points + gain, depth - 1, first or ("L", tr, lc))
                done_at.pop(tr, None)
            # Pick stops.
            if len(inv) < CAPACITY:
                dist = st.dist_from(cur)
                for typ in wanted:
                    cells = sorted((c for c, m in self.reach.items() if typ in m), key=lambda c: dist.get(c, INF))
                    for c in cells[: self.CELLS_PER_TYPE]:
                        dd = dist.get(c, INF)
                        if dd == INF:
                            continue
                        rec(c, t + dd + 1, inv + [typ], need, points, depth - 1,
                            first or ("P", typ, self.reach[c][typ], c))

        rec(pos, 0, list(inv), {tr: Counter(n) for tr, n in need.items()}, 0, self.DEPTH, None)
        self.last_seq = ()
        return best[0][1]


class Brain:
    def __init__(self):
        self.store: Store | None = None
        self.plans: dict[int, list] = {}  # bot id -> list of [item_id, type, truck_id]
        self.held_pref: dict[int, Counter] = {}  # bot id -> (item type, truck) commitments
        self.stuck: dict[int, int] = {}  # bot id -> rounds without progress
        self.starve: dict[int, int] = {}  # bot id -> rounds working on a task without a pickup/load
        self.last_seen: dict[int, tuple] = {}
        self.rng = random.Random(7)
        self.solo_planner = None
        self.routes: dict[int, tuple] = {}  # bot id -> stops from RegretAssigner
        self.stock_target: dict[int, tuple] = {}  # bot id -> (item id, type) being stocked
        self.history: dict[int, deque] = {}
        self.game_t0 = 0.0
        self.prev_pos: dict[int, tuple | None] = {}

    # ---------- job assignment ----------

    def route_time(self, pos, picks, load_trucks, ready, closing=()):
        """Plan a job's stops. Returns (rounds until the last load, truck visit order, cost).

        cost = rounds + CLOSE_W x delay at every truck in `closing` (trucks whose remaining
        items are all spoken for). Delay is measured against heading straight to that truck
        once its own items are on board, so detours that hold a full order back cost extra.
        """
        st = self.store
        t, cur = 0, pos
        earliest = {}
        for _item_id, _typ, truck, cell in picks:
            t += st.d(cur, cell) + 1
            cur = cell
            if truck in closing:
                dd, _ = st.d_load(cur, truck)
                earliest[truck] = max(t + dd, ready[truck]) + 1
        for truck in closing:
            if truck not in earliest:
                dd, _ = st.d_load(pos, truck)
                earliest[truck] = max(dd, ready[truck]) + 1
        if not load_trucks:
            return t, [], t
        best, best_order = (INF, INF, INF), None
        orders = permutations(load_trucks) if len(load_trucks) <= 3 else [tuple(load_trucks)]
        for order in orders:
            tt, c, delay, arrivals = t, cur, 0, 0
            for tr in order:
                dd, lc = st.d_load(c, tr)
                if lc is None:
                    tt = INF
                    break
                tt = max(tt + dd, ready[tr]) + 1
                c = lc
                arrivals += tt
                if tr in closing:
                    delay += max(0, tt - earliest[tr])
            # Cheapest overall, then the order that serves early trucks first.
            score = (tt + CLOSE_W * delay, tt, arrivals)
            if score < best:
                best, best_order = score, list(order)
        return best[1], best_order, best[0]

    def best_pick_cell(self, cur, typ, truck):
        st = self.store
        best, best_choice = INF, None
        dist = st.dist_from(cur)
        for item_id in st.items_by_type.get(typ, ()):
            for cell in st.access[item_id]:
                v = dist.get(cell, INF)
                if v == INF:
                    continue
                v += st.d_load(cell, truck)[0] * 0.5
                if v < best:
                    best, best_choice = v, (item_id, cell)
        return best_choice

    def build_job(self, pos, held, free_cap, remaining, ready, unit_value):
        """Greedy: keep adding pickups while the points-per-round rate improves.

        Arrivals at trucks the job would close are charged extra (CLOSE_W), so a bot
        carrying an order's last item does not detour to other trucks first.
        """
        picks = []
        value = sum(unit_value[t] * n for t, n in held.items())
        trucks = set(held)
        rem = {t: Counter(c) for t, c in remaining.items()}
        left = {t: sum(max(0, n) for n in c.values()) for t, c in rem.items()}
        closing = {t for t in trucks if left.get(t, 0) == 0}
        _tt, _, cost = self.route_time(pos, picks, trucks, ready, closing)
        rate = value / cost if value and cost else 0.0
        for _ in range(free_cap):
            cur = picks[-1][3] if picks else pos
            best = None
            for tr, cnt in rem.items():
                for typ, n in cnt.items():
                    if n <= 0:
                        continue
                    choice = self.best_pick_cell(cur, typ, tr)
                    if choice is None:
                        continue
                    cand = picks + [(choice[0], typ, tr, choice[1])]
                    close = closing | {tr} if left[tr] == 1 else closing
                    tt, _, cost = self.route_time(pos, cand, trucks | {tr}, ready, close)
                    if tt == INF:
                        continue
                    r = (value + unit_value[tr]) / cost
                    if best is None or r > best[0]:
                        best = (r, cand, tr, typ, close)
            if best is None or best[0] <= rate * FILL:
                break
            rate, picks, closing = max(rate, best[0]), best[1], best[4]
            trucks.add(best[2])
            value += unit_value[best[2]]
            rem[best[2]][best[3]] -= 1
            left[best[2]] -= 1
        return rate, picks

    def stock_job(self, bid, p, inv, stock_count):
        """Anticipatory stocking for idle bots (item, type) or None.

        Idea from scenario-based / anticipatory dynamic vehicle routing (Bent & Van Hentenryck,
        Operations Research 2004; Ghiani et al., Transportation Research E 2009): use the
        known demand distribution to pre-position resources before requests arrive. Order item
        types are uniform over the store's products, so idle bots keep a balanced stock of
        types (at most STOCK per bot, STOCK_PER_TYPE fleet-wide) and wait near the bays; a new
        order's items are then committed straight from that stock.
        """
        if not STOCK or len(inv[bid]) >= min(CAPACITY, STOCK):
            self.stock_target.pop(bid, None)
            return None
        if bid in self.stock_target:
            return self.stock_target[bid]
        st = self.store
        cap = STOCK_PER_TYPE
        options = [t for t in st.items_by_type if stock_count[t] < cap]
        if not options:
            return None
        low = min(stock_count[t] for t in options)
        dist = st.dist_from(p)
        best = None
        for typ in options:
            if stock_count[typ] != low:
                continue
            for item_id in st.items_by_type[typ]:
                for cell in st.access[item_id]:
                    d = dist.get(cell, INF) + 0.5 * st.dist_to_set(frozenset(st.all_load_cells)).get(cell, INF)
                    if best is None or d < best[0]:
                        best = (d, item_id, typ)
        if best is None:
            return None
        self.stock_target[bid] = (best[1], best[2])
        stock_count[best[2]] += 1
        return self.stock_target[bid]

    # ---------- movement ----------

    def astar(self, me, start, goals, hold, res, unplanned, horizon, back=None):
        """Space-time A* from start to any goal cell where the bot can stay `hold` steps.

        unplanned: cells of bots not yet planned. They block step 1 (their move is
        unknown) and are discouraged afterwards so traffic routes around them.
        Returns the cell sequence from t=0, or a partial path toward the goal.
        """
        st = self.store
        hmap = st.dist_to_set(frozenset(goals))
        if start not in hmap:
            return None
        load_row = st.load_row
        guide = st.guide

        def can_hold(c, t):
            return all(res.can_be(me, c, k) for k in range(t + 1, min(t + hold, horizon + 2) + 1))

        start_key = (start, 0)
        parent = {start_key: None}
        gbest = {start_key: 0.0}
        heap = [(float(hmap[start]), 0.0, 0, start)]
        best_partial, best_score = start_key, (0, float(hmap[start]))
        expansions = 0
        key = None
        while heap:
            f, g, t, c = heapq.heappop(heap)
            if g > gbest.get((c, t), INF):
                continue
            expansions += 1
            if c in goals and can_hold(c, t):
                key = (c, t)
                break
            if (-t, f) < best_score:
                best_partial, best_score = (c, t), (-t, f)
            if t >= horizon or expansions > MAX_EXPANSIONS:
                continue
            nt = t + 1
            for n in st.nbrs[c] + [c]:
                hn = hmap.get(n)
                if hn is None or not res.can_be(me, n, nt):
                    continue
                # Waiting now costs a little more than waiting later; otherwise a
                # bot that must make way plans to leave "next round" every round.
                cost = 1.0 + 0.02 * (horizon - t) if n == c else 1.0
                if n in load_row and n not in goals:
                    cost += ROW_TAX  # keep through-traffic off the bay row
                cost += guide.get((c, n), 0.0)
                if n != c:
                    if not res.can_arrive(me, n, nt):
                        continue
                    if n in unplanned:
                        if nt == 1:
                            continue
                        cost = 1.6
                    if nt == 1 and n == back:
                        cost += 1.5  # discourage undoing last round's move
                ng = g + cost
                k = (n, nt)
                if ng < gbest.get(k, INF):
                    gbest[k] = ng
                    parent[k] = (c, t)
                    heapq.heappush(heap, (ng + hn, ng, nt, n))
        if key is None:
            key = best_partial
        path = []
        while key is not None:
            path.append(key[0])
            key = parent[key]
        return path[::-1]

    def solo(self, state, b, need, ready, trucks):
        st = self.store
        if self.solo_planner is None:
            self.solo_planner = SoloPlanner(st)
        bid, p, inv = b["id"], tuple(b["position"]), list(b["inventory"])
        docked = {t for t in need if trucks[t]["state"] == "docked"}
        here = next((t for t, cells in st.load_cells.items() if p in cells), None)
        if here in docked and Counter(inv) & need[here]:
            return [{"bot": bid, "action": "load"}]
        stop = self.solo_planner.plan(p, inv, need, ready, docked)
        if stop is None:
            goal = {p} if p in st.parking else st.parking
        elif stop[0] == "P":
            if p == stop[3]:
                return [{"bot": bid, "action": "pick_up", "item_id": stop[2]}]
            goal = {stop[3]}
        else:
            cells = set(st.load_cells[stop[1]])
            if p in cells:
                return [{"bot": bid, "action": "wait"}]
            goal = {stop[2]}
        dist = st.dist_to_set(frozenset(goal))
        nxt = min(st.nbrs[p] + [p], key=lambda c: (dist.get(c, INF), c != p))
        move = MOVES.get((nxt[0] - p[0], nxt[1] - p[1]))
        return [{"bot": bid, "action": move or "wait"}]

    def multi_solo(self, state, bots, need, ready, trucks, t0):
        """Sequential lookahead for small fleets: each bot, in turn, plans its best stop
        sequence (SoloPlanner) on the units earlier bots have not claimed."""
        st = self.store
        if self.solo_planner is None:
            self.solo_planner = SoloPlanner(st)
        pos = {b["id"]: tuple(b["position"]) for b in bots}
        left = {t: Counter(c) for t, c in need.items()}
        intents = {}
        # Bots carrying the most useful items plan first.
        order = sorted(bots, key=lambda b: -sum((Counter(b["inventory"]) & sum(need.values(), Counter())).values()))
        truck_ids = sorted(t["id"] for t in state["trucks"])
        for b in order:
            bid, p, inv = b["id"], pos[b["id"]], list(b["inventory"])
            if DEDICATED:
                own = truck_ids[bid % len(truck_ids)]
                left_b = {own: left[own]} if own in left else {}
            else:
                left_b = left
            here = next((t for t, cells in st.load_cells.items() if p in cells), None)
            if here is not None and trucks[here]["state"] == "docked" and Counter(inv) & left_b.get(here, Counter()):
                intents[bid] = ("act", {"bot": bid, "action": "load"})
                left[here] -= Counter(inv) & left[here]
                continue
            stop = self.solo_planner.plan(p, inv, left_b, ready, set())
            for s_ in self.solo_planner.last_seq:
                if s_[0] == "L":
                    left[s_[1]] -= Counter(s_[2])
            # Picks in the sequence that are not loaded within it still claim nothing.
            if stop is None:
                park = st.parking
                intents[bid] = ("go", {p} | {n for n in st.nbrs[p] if n in park} if p in park else park, HORIZON + 2, 4)
            elif stop[0] == "P":
                if p == stop[3]:
                    intents[bid] = ("act", {"bot": bid, "action": "pick_up", "item_id": stop[2]})
                else:
                    intents[bid] = ("go", {stop[3]}, 2, 1)
            else:
                tr = stop[1]
                cells = set(st.load_cells[tr])
                if p in cells:
                    intents[bid] = ("go", {p}, HORIZON + 2, 0)
                else:
                    intents[bid] = ("go", cells, max(2, ready[tr] + 2), 0 if ready[tr] == 0 else 2)
        movers = [bid for bid, it in intents.items() if it[0] == "go"]
        for bid in movers:
            if intents[bid][3] <= 1:
                self.starve[bid] = self.starve.get(bid, 0) + 1
            else:
                self.starve[bid] = 0
        order_ids = sorted(movers, key=lambda bid: (intents[bid][3] - min(self.stuck[bid], 12) / 3 - self.starve.get(bid, 0) / 4, bid))
        for _attempt in range(4):
            acts, failed = self.plan_moves(bots, pos, intents, order_ids, t0)
            if failed is None:
                break
            order_ids.remove(failed)
            order_ids.insert(0, failed)
        return [acts[b["id"]] for b in sorted(bots, key=lambda b: b["id"])]

    def plan_moves(self, bots, pos, intents, order, t0):
        """Plan movers in priority order. Returns (actions, first bot left in a conflict)."""
        st = self.store
        res = Reservations(st.spawn)
        for b in bots:
            res.occ[(pos[b["id"]], 0)] = b["id"]
        acts = {}
        for bid, intent in intents.items():
            if intent[0] == "act":
                acts[bid] = intent[1]
                res.add(bid, [pos[bid]], 1, HORIZON)
        unplanned = {bid: pos[bid] for bid in order}
        failed = None
        self._plan_cost = 0.0
        for bid in order:
            p = unplanned.pop(bid)
            _, goals, hold, _rank = intents[bid]
            others = set(unplanned.values()) - {st.spawn}
            path = None
            if time.monotonic() - t0 < ROUND_BUDGET:
                path = self.astar(bid, p, goals, hold, res, others, HORIZON, self.prev_pos.get(bid))
            weight = RANK_W.get(_rank, 1.0)
            hmap = st.dist_to_set(frozenset(goals))
            if not path or len(path) < 2:
                if failed is None and not (res.can_be(bid, p, 1) and res.can_be(bid, p, 2)):
                    failed = bid  # standing still breaks someone else's plan
                res.add(bid, [p], HORIZON + 2, HORIZON)
                acts[bid] = {"bot": bid, "action": "wait"}
                self._plan_cost += weight * (HORIZON + hmap.get(p, 50))
                continue
            # Estimated arrival: rounds used in the window + remaining distance at its end.
            end = path[-1]
            self._plan_cost += weight * ((len(path) - 1 if end in goals else HORIZON) + hmap.get(end, 50))
            res.add(bid, path, hold, HORIZON)
            (x, y), (nx, ny) = path[0], path[1]
            move = MOVES.get((nx - x, ny - y))
            acts[bid] = {"bot": bid, "action": move} if move else {"bot": bid, "action": "wait"}
        return acts, failed

    def plan_pibt(self, bots, pos, intents, order):
        """One-step moves with Priority Inheritance with Backtracking (PIBT).

        Okumura, Machida, Defago & Tamura, "Priority Inheritance with Backtracking for
        Iterative Multi-agent Path Finding", IJCAI 2019 (arXiv:1901.11282).
        Agents choose their next cell in priority order, nearest-to-goal first. An agent
        wanting an occupied cell lends its priority to the occupant, which must move away
        (it may not swap into the requester's cell); if it cannot, the request backtracks
        and the requester tries its next cell.

        Adapted to this game's ID-order moves: a bot can step into a cell its occupant
        vacates this round only if the occupant has a lower ID (it moves first). A
        higher-ID blocker is still pushed away, and the requester waits one round.
        """
        st = self.store
        spawn = st.spawn
        occ = {pos[b["id"]]: b["id"] for b in bots if pos[b["id"]] != spawn}
        nxt, reserved, acts, dist = {}, {}, {}, {}
        for bid, intent in intents.items():
            if intent[0] == "act":
                acts[bid] = intent[1]
                nxt[bid] = pos[bid]
                reserved[pos[bid]] = bid
            else:
                dist[bid] = st.dist_to_set(frozenset(intent[1]))

        def free(c):
            return c == spawn or c not in reserved

        def take(i, c):
            nxt[i] = c
            if c != spawn:
                reserved[c] = i

        def pibt(i, parent):
            p = pos[i]
            d = dist[i]
            cands = st.nbrs[p] + [p]
            self.rng.shuffle(cands)
            cands.sort(key=lambda c: d.get(c, INF))
            for c in cands:
                if not free(c) or (parent is not None and c == pos[parent]):
                    continue
                k = occ.get(c)
                if c == p or k is None or k == i:
                    take(i, c)
                    return True
                if k in nxt:  # occupant already planned to leave
                    if k < i:
                        take(i, c)
                        return True
                    continue  # it moves after me, so the cell is still full when I move
                if k not in dist:
                    continue
                if k < i:
                    take(i, c)
                    if pibt(k, i):
                        return True
                    continue  # child kept its cell; try my next option
                # Higher-ID blocker: push it now, follow next round.
                if parent is None and free(p):
                    take(i, p)
                    reserved[c] = i  # the blocker must actually leave c
                    if pibt(k, i):
                        if reserved.get(c) == i:
                            del reserved[c]
                        return True
                    if reserved.get(c) == i:
                        del reserved[c]
                    del reserved[p]
                    del nxt[i]
            if free(p):
                take(i, p)
            else:
                nxt[i] = p  # parent wanted my cell; its move will fail this round
            return False

        for bid in order:
            if bid not in nxt:
                pibt(bid, None)
        for bid in order:
            (x, y), (nx, ny) = pos[bid], nxt.get(bid, pos[bid])
            move = MOVES.get((nx - x, ny - y))
            acts[bid] = {"bot": bid, "action": move} if move else {"bot": bid, "action": "wait"}
        return acts

    # ---------- main decision ----------

    def decide(self, state: dict) -> list[dict]:
        global ASSIGN_BUDGET, PP_BUDGET, PP_TRIES
        t0 = time.monotonic()
        if self.store is None or self.store.width != state["grid"]["width"]:
            self.store = Store(state)
            configure(len(state["bots"]))
            self.game_t0 = t0
        # Spend more planning time only while the whole game stays well inside its limit
        # (wall clock since the first round, so server time between rounds counts too).
        a0, p0, k0 = BASE_BUDGETS
        done = state["round"]
        used = t0 - self.game_t0
        rounds_left = max(1, state.get("max_rounds", 300) - done)
        allowed = (0.8 * GAME_LIMIT - used) / rounds_left
        big = BIG_BUDGET > 1 and (done < 10 or allowed > 1.3 * used / done)
        f = BIG_BUDGET if big else 1.0
        ASSIGN_BUDGET, PP_BUDGET, PP_TRIES = a0 * f, p0 * f, int(round(k0 * f))
        st = self.store
        bots = sorted(state["bots"], key=lambda b: b["id"])
        pos = {b["id"]: tuple(b["position"]) for b in bots}
        inv = {b["id"]: list(b["inventory"]) for b in bots}
        trucks = {t["id"]: t for t in state["trucks"]}

        # Stuck: no pickup/load and only revisiting recent cells (covers oscillation).
        for b in bots:
            bid = b["id"]
            hist = self.history.setdefault(bid, deque(maxlen=6))
            prev_inv = self.last_seen.get(bid)
            if prev_inv != tuple(inv[bid]):
                self.starve[bid] = 0
            if prev_inv != tuple(inv[bid]) or pos[bid] not in hist:
                self.stuck[bid] = 0
            else:
                self.stuck[bid] = self.stuck.get(bid, 0) + 1
            self.prev_pos[bid] = hist[-1] if hist else None
            hist.append(pos[bid])
            self.last_seen[bid] = tuple(inv[bid])

        need, ready = {}, {}
        for tr in state["trucks"]:
            order = tr["order"]
            if tr["state"] == "leaving" or not order or order.get("complete"):
                continue
            n = Counter(order["items_required"]) - Counter(order["items_delivered"])
            if n:
                need[tr["id"]] = n
                ready[tr["id"]] = 0 if tr["state"] == "docked" else tr["rounds_until_back"]
        if SOLO and len(bots) == 1:
            return self.solo(state, bots[0], need, ready, trucks)
        if MULTI_SOLO and len(bots) <= MULTI_SOLO:
            return self.multi_solo(state, bots, need, ready, trucks, t0)
        remaining = {t: Counter(c) for t, c in need.items()}
        unit_value = {t: 1 + 5 / sum(c.values()) for t, c in need.items()}

        # 1. Commit carried items to trucks. Last round's commitments stand while
        # still needed (stops bots flip-flopping); the rest go earliest-delivery first.
        held = {b["id"]: Counter() for b in bots}
        commit = {}
        loose = []
        for b in bots:
            bid = b["id"]
            prev = Counter(self.held_pref.get(bid, Counter()))
            mine = Counter()
            for idx, typ in enumerate(inv[bid]):
                tr = next((t for (ty, t), n in prev.items() if ty == typ and n > 0 and remaining.get(t, Counter())[typ] > 0), None)
                if tr is None:
                    loose.append((bid, idx, typ))
                    continue
                prev[(typ, tr)] -= 1
                remaining[tr][typ] -= 1
                held[bid][tr] += 1
                mine[(typ, tr)] += 1
            commit[bid] = mine
        cands = []
        for bid, idx, typ in loose:
            for tr in need:
                if need[tr][typ] > 0:
                    dd, _ = st.d_load(pos[bid], tr)
                    cands.append((max(dd, ready[tr]), bid, idx, tr, typ))
        cands.sort()
        used = set()
        for _eta, bid, idx, tr, typ in cands:
            if (bid, idx) in used or remaining[tr][typ] <= 0:
                continue
            used.add((bid, idx))
            remaining[tr][typ] -= 1
            held[bid][tr] += 1
            commit[bid][(typ, tr)] += 1
        self.held_pref = commit

        if ASSIGN == "regret" and len(bots) >= REGRET_MIN_BOTS:
            self.routes = RegretAssigner(st, ready, self.rng).assign(
                bots, pos, inv, held, remaining, self.routes, deadline=t0 + ASSIGN_BUDGET
            )
            self.plans = {b: [[s[3], s[1], s[2]] for s in r if s[0] == "P"] for b, r in self.routes.items()}
        else:
            # 2. Keep still-valid planned pickups.
            for b in bots:
                bid = b["id"]
                keep = []
                room = CAPACITY - len(inv[bid])
                for p in self.plans.get(bid, []):
                    _item_id, typ, tr = p
                    if len(keep) < room and tr in remaining and remaining[tr][typ] > 0:
                        remaining[tr][typ] -= 1
                        keep.append(p)
                self.plans[bid] = keep

            # 3. Greedy assignment of new pickups to bots without pending pickups.
            heap = []
            for b in bots:
                bid = b["id"]
                if self.plans[bid] or len(inv[bid]) >= CAPACITY:
                    continue
                rate, picks = self.build_job(pos[bid], held[bid], CAPACITY - len(inv[bid]), remaining, ready, unit_value)
                if picks:
                    heap.append((-rate, bid, picks))
            heapq.heapify(heap)
            while heap:
                _neg, bid, picks = heapq.heappop(heap)
                check = Counter((p[2], p[1]) for p in picks)
                if all(remaining[tr][typ] >= n for (tr, typ), n in check.items()):
                    for (tr, typ), n in check.items():
                        remaining[tr][typ] -= n
                    self.plans[bid] = [[p[0], p[1], p[2]] for p in picks]
                else:
                    rate, picks = self.build_job(pos[bid], held[bid], CAPACITY - len(inv[bid]), remaining, ready, unit_value)
                    if picks:
                        heapq.heappush(heap, (-rate, bid, picks))


        # Stock levels: uncommitted carried items per type, plus stock pickups under way.
        stock_count = Counter()
        for b in bots:
            loose = Counter(inv[b["id"]])
            for (typ, _tr), n in self.held_pref.get(b["id"], Counter()).items():
                loose[typ] -= n
            stock_count.update(+loose)
        for bid, (_item, typ) in list(self.stock_target.items()):
            if self.plans.get(bid) or held[bid]:
                del self.stock_target[bid]  # got real work; drop the stock trip
            else:
                stock_count[typ] += 1

        # 4. Decide each bot's immediate action or movement goal.
        intents = {}  # bid -> ("act", action) | ("go", goals, hold, rank)
        for b in bots:
            bid = b["id"]
            p = pos[bid]
            here = next((t for t, cells in st.load_cells.items() if p in cells), None)
            if (
                here is not None
                and trucks[here]["state"] == "docked"
                and here in need
                and any(need[here][typ] > 0 for typ in inv[bid])
            ):
                intents[bid] = ("act", {"bot": bid, "action": "load"})
                continue
            plan = self.plans[bid]
            route = self.routes.get(bid) if ASSIGN == "regret" else None
            first_load = route[0][1] if route and route[0][0] == "L" and held[bid].get(route[0][1]) else None
            if plan and first_load is None:
                _item_id, typ, _tr = plan[0]
                adjacent = [i for i in st.items_by_type.get(typ, ()) if p in st.access[i]]
                if adjacent:
                    intents[bid] = ("act", {"bot": bid, "action": "pick_up", "item_id": adjacent[0]})
                    plan.pop(0)
                    if route and route[0][0] == "P":
                        self.routes[bid] = route[1:]
                else:
                    intents[bid] = ("go", set(st.access[plan[0][0]]), 2, 1)
                continue
            if held[bid]:
                if first_load is not None:
                    tr = first_load
                else:
                    closing = {t for t in held[bid] if sum(max(0, n) for n in remaining[t].values()) == 0}
                    _, order, _ = self.route_time(p, [], set(held[bid]), ready, closing)
                    tr = order[0]
                cells = st.load_cells[tr]
                dd, _ = st.d_load(p, tr)
                if p in cells:
                    intents[bid] = ("go", {p}, HORIZON + 2, 0)
                elif ready[tr] - dd > STAGE_MARGIN:
                    # Truck still away: wait at a staging cell off the corridor.
                    goals = {p} if p in st.staging[tr] else st.staging[tr]
                    intents[bid] = ("go", goals, HORIZON + 2, 3)
                else:
                    intents[bid] = ("go", set(cells), max(2, ready[tr] - dd + 2), 0 if ready[tr] == 0 else 2)
                continue
            stock = self.stock_job(bid, p, inv, stock_count)
            if stock is not None:
                item_id, typ = stock
                if p in st.access[item_id]:
                    intents[bid] = ("act", {"bot": bid, "action": "pick_up", "item_id": item_id})
                    stock_count[typ] += 1
                    self.stock_target.pop(bid, None)
                else:
                    intents[bid] = ("go", set(st.access[item_id]), 2, 3)
                continue
            park = st.stock_park if STOCK and inv[bid] else (st.central_park if CENTRAL_PARK else st.parking)
            if p in park:
                intents[bid] = ("go", {p} | {n for n in st.nbrs[p] if n in park}, HORIZON + 2, 4)
            else:
                intents[bid] = ("go", park, HORIZON + 2, 4)

        # 5. Prioritized planning: acting bots, then stuck bots, then by role.
        # A bot that cannot get out of a higher-priority bot's way jumps to the
        # front and planning restarts, so dead-end standoffs resolve.
        movers = [bid for bid, intent in intents.items() if intent[0] == "go"]
        for bid in movers:
            if intents[bid][3] <= 1:
                self.starve[bid] = self.starve.get(bid, 0) + 1

        def priority(bid):
            _, goals, _hold, rank = intents[bid]
            jitter = self.rng.random() * 3 if self.stuck[bid] > 3 else 0
            togo = st.dist_to_set(frozenset(goals)).get(pos[bid], INF) if rank <= 1 else 0
            return (rank - min(self.stuck[bid], 12) / 3 - self.starve.get(bid, 0) / 4 + jitter, togo, bid)

        order = sorted(movers, key=priority)
        if MOVER == "pibt":
            acts = self.plan_pibt(bots, pos, intents, order)
            return [acts[b["id"]] for b in bots]
        for _attempt in range(4):
            acts, failed = self.plan_moves(bots, pos, intents, order, t0)
            if failed is None or time.monotonic() - t0 > ROUND_BUDGET / 2:
                break
            order.remove(failed)
            order.insert(0, failed)
        # Randomized priority orders (Bennewitz, Burgard & Thrun, RAS 2002): try a few
        # perturbed orders and keep the joint plan with the lowest weighted arrival estimate.
        best_cost = self._plan_cost
        for _k in range(PP_TRIES if len(bots) >= PP_MIN_BOTS else 0):
            if time.monotonic() - t0 > PP_BUDGET:
                break
            alt = list(order)
            for _ in range(max(1, len(alt) // 4)):
                i = self.rng.randrange(len(alt))
                j = max(0, i - self.rng.randint(1, 3))
                alt.insert(j, alt.pop(i))
            acts2, failed2 = self.plan_moves(bots, pos, intents, alt, t0)
            if failed2 is None and self._plan_cost < best_cost:
                best_cost, acts, order = self._plan_cost, acts2, alt
        elapsed = time.monotonic() - t0
        if elapsed > 0.3:
            log(f"round {state['round']}: slow decision {elapsed:.2f}s")
        return [acts[b["id"]] for b in bots]


def main() -> None:
    brain = Brain()
    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            log("could not parse input line")
            continue
        kind = message.get("type")
        if kind == "hello":
            print(json.dumps({"type": "ready", "protocol_version": 1}), flush=True)
        elif kind == "game_state":
            try:
                actions = brain.decide(message)
            except Exception as exc:  # never die mid-game; all bots wait instead
                log(f"round {message.get('round')}: error {exc!r}")
                brain.plans = {}
                actions = []
            print(json.dumps({"round": message["round"], "actions": actions}), flush=True)
        elif kind in ("game_over", "game_end"):
            log(f"{kind}: {json.dumps(message)}")
            break


if __name__ == "__main__":
    main()
