# Grocery Bot notes

Running log of what was tried, what worked, and the scores behind each decision.
Online games use the daily allowance (50/day); offline benchmarks do not.

## Online games (recorded on grocerybot.no)

| Date (UTC) | Store | Bot version | Score | Trucks | Items | Notes |
|---|---|---|---|---|---|---|
| 2026-10-28 | Easy | starter (`5793ba2`) | **145** | 17 | 60 | First game; rank #160 afterwards. Run id `5d6a5330-4af5-4479-a401-d95b01cbce02` |
| 2026-10-28 | Medium | `a67cf37` | **201** | 22 | 91 | Run id `f4f56021-2ae7-421c-bf05-2ff96cb2ad51` (offline mean 195.5) |
| 2026-10-28 | Hard | `a67cf37` | **203** | 22 | 93 | Run id `f8521d4d-a249-4693-a352-f9c8c2ab7de4` (offline mean 230.3) |
| 2026-10-28 | Expert | `a67cf37` | **228** | 22 | 118 | Run id `c72c88cb-8470-4345-9078-d101a5a01a13` (offline mean 227.3) |
| 2026-10-28 | Nightmare | `a67cf37` | **518** | 49 | 273 | Run id `f8e0db35-dd10-48eb-bb6c-4a275c667a89` (offline mean 534.5); rank #128 afterwards |

Best per store: Easy 145 · Medium 201 · Hard 203 · Expert 228 · Nightmare 518. Total 1295 (rank #128).

## Offline benchmarks

Unless noted: mean of 6 games per store (`standard-v1` + `evaluation-v1`, 3 each).
Measure with the helper script described below, or with
`grocerybot benchmark --suite standard-v1 --compare baseline`.

| Version | Easy | Medium | Hard | Expert | Nightmare | Sum |
|---|---|---|---|---|---|---|
| Starter bot (standard-v1 only, 3 games) | 140 | 152.7 | 150.3 | 112.3 | 199 | 754.3 |
| Starter bot (evaluation-v1 only, 3 games) | 146.7 | 163.7 | 139 | 119 | 197.3 | 765.7 |
| `2d1d87e` staging + starvation priority | 145.2 | 193.7 | 207.5 | 209.7 | 454.0 | 1210.0 |
| `29e09b6` sticky carried-item commitments | 144.2 | 196.5 | 216.0 | 205.2 | 487.2 | 1249.0 |
| `0a4ba28` parking away from shelves + bay-row tax 0.5 | 143.8 | 195.5 | 229.5 | 223.7 | 516.5 | 1309.0 |
| `a67cf37` leave staging 14 rounds early (**current**) | 143.8 | 195.5 | 230.3 | 227.3 | 534.5 | **1331.5** |

Per-round decision time (Nightmare): ~7 ms mean, ~105 ms worst. Limit: 2 s per round, 5 min per game.

### Local simulator (`tools/sim.py`, Phase 1)

Validated by replaying all 5 recorded online games (recorded actions in, states compared):
**0 mismatches over 1,695 rounds**, and all five final scores reproduce exactly (145, 201, 203, 228, 518).
Orders: size uniform in the documented range, types uniform over the store's products (matches
recorded frequencies). Trip time uniform in the documented range; `rounds_until_back` on leaving = trip + 2.

```bash
python3 tools/sim.py validate ~/.local/share/grocerybot/runs/*.jsonl
```
```bash
python3 tools/sim.py run --seeds 1-50 --jobs 4
```

50-seed baseline for `a67cf37` (95% interval on the mean ≈ 2 × standard error):

| Store | Mean | SD | ±95% | Min | Max | Worst reply |
|---|---|---|---|---|---|---|
| Easy | 144.0 | 7.4 | 2.1 | 125 | 156 | 3 ms |
| Medium | 196.9 | 11.8 | 3.3 | 168 | 219 | 7 ms |
| Hard | 218.6 | 12.8 | 3.6 | 180 | 253 | 21 ms |
| Expert | 217.6 | 10.9 | 3.1 | 189 | 240 | 71 ms |
| Nightmare | 529.2 | 22.8 | 6.4 | 475 | 588 | 153 ms |
| **Sum** | **1306.4** | | | | | |

A change counts as real when it moves a store's 50-seed mean by more than about twice the ±95% figure.
50 seeds × 5 stores takes ~95 s on 4 cores.

## What worked

| Change | Effect |
|---|---|
| Rate-based greedy jobs (points per round), multi-truck trips, pre-picking for away trucks | Medium +49, Hard +66, Expert +95 vs starter on first try |
| Wait cost slightly higher early than late in space-time A* | Fixed "everyone waits forever" freezes; Nightmare 102 → 384 (3-game standard-v1) |
| Reversal penalty + stuck = revisiting recent cells | Fixed back-and-forth livelocks; Expert one game 18 → 171+ |
| Priority restarts (bot that can't get out of the way plans first) | Needed for 1-wide dead-end standoffs |
| Staging cells off the bay row for trucks still away; docked trucks first in stop order | Nightmare +23 |
| Starvation priority (rounds working without a pickup/load) | Expert +11, Nightmare +21 |
| Sticky carried-item commitments | Sum 1210 → 1249 (Nightmare +33) |
| Parking excludes shelf-access cells; +0.5 cost on bay-row cells passed through | Sum 1249 → 1309 |
| Leave staging when `ready - distance ≤ 14` (was 4) | Sum 1309 → 1331.5; 25 and 99 gave 1327.8 |

## What did not work

| Change | Result | Why we think so |
|---|---|---|
| Plain ID-order planning that lets bots plan through others | Nightmare 102–161 with long deadlocks | Corridor standoffs on row 1 |
| Any-order planning + stuck priority, without wait tie-break | Hard 32, Nightmare 42 | Bots kept postponing "make way" moves |
| Smaller jobs so more bots work in parallel (fair share of open items) | Sum 1249 → 1132 (Nightmare −78) | More bots moving = more congestion |
| Capping active bots (6 / 10 / 14) | Nightmare 398 / 456 / 489 vs 487 uncapped | No gain; congestion isn't fixed by idling bots |
| Bay-row tax 1.0 | Sum 1299 (Nightmare 528, but one Hard game 151) | 0.5 is safer across stores |
| Bots waiting on load cells of away trucks | Blocked the top corridor | Replaced by staging cells |

## Observations

- Each store layout is fixed; only orders and truck timing vary. Aisles between shelf pairs are 1 cell wide; row 1 holds every bay's load cells and is also the main corridor.
- Trucks are docked ~70% of the time waiting for items. On Nightmare a docked truck still takes a median 25–35 rounds to finish even when ~80% of its items are already carried at docking — delivery congestion is the bottleneck.
- On Nightmare ~45% of bot-rounds were idle while trucks waited (before parking fixes).

## Ideas not yet tried

- Easy: exhaustive route search for the single bot (currently about even with the starter).
- Insertion-based assignment that minimises each truck's completion time.
- Per-store tuning of `ROW_TAX` / `STAGE_MARGIN` / `HORIZON` with more seeds.

## Tooling

Analysis scripts are in `tools/`: a recorder wrapper that logs every
`game_state`, plus freeze, docking-time and timing analysers. `bench2.sh` ran `standard-v1` and
`evaluation-v1` in parallel via `grocerybot --json benchmark` and averaged `data.cases[].score` per store.

## Long-term plan

Current best (online): Easy 145 · Medium 201 · Hard 203 · Expert 228 · Nightmare 518 = **1295**.
The leaderboard sums raw best scores, so a point is worth the same on every store. Most upside is
on Nightmare/Expert (trucks docked ~70% of the time) and on Easy (no gain over starter yet).

Rough ceilings if every truck were filled the moment it docked
(rounds ÷ cycle time × trucks × (avg items + 5)): Easy ~250, Medium ~330, Hard ~520,
Expert ~600, Nightmare ~1300. The ceilings ignore how far robots have to walk, but they show
the bigger stores have the most room.

### Phase 1 — Measure better (before more tuning)

1. **Local simulator** in `tools/sim.py` that implements the published rules (PROTOCOL.md):
   ID-order moves, spawn exemption, pickup adjacency, load rules, truck cycle with the documented
   away-time ranges. Validate it by replaying recorded games (`~/.local/share/grocerybot/runs/`)
   and checking positions and scores match round for round. Use it only for evaluation —
   the bot itself must still use only the public state.
2. **Many seeds**: with the simulator, run 50+ order/truck seeds per store so ±5-point
   changes are detectable. The CLI suites give only 7 seeds per store; keep them as the
   final check before an online game.
3. **Regression gate**: `bench2.sh` must not drop any store by more than its noise band.
   Record every experiment in this file (worked / did not work).

### Phase 2 — Delivery speed on big stores (largest expected gain)

1. **Load-cell scheduling**: book each truck's 3 load cells in time slots, so robots arrive in
   order instead of crowding row 1. Order the queue so the robot that completes the order goes
   last, and every robot leaves the cell right after loading.
2. **Completion-time assignment**: replace the per-robot points-per-round greedy with
   insertion that minimises each truck's finish time. A unit goes to the robot that delivers it
   earliest, counting the delay it adds to that robot's other units. Prefer finishing nearly
   complete trucks.
3. **Better collision resolution**: try PIBT (priority inheritance with backtracking) or
   LaCAM-style one-step planning instead of windowed A* with restarts. These are built for many
   agents in narrow corridors. Keep the ID-order move rule exact.
4. **Traffic rules**: one-way aisles/lanes per store (fixed layouts make this cheap to
   hand-tune), plus the bay-row tax per store.
5. **Smarter waiting**: robots waiting for a truck that is still away take the nearest free cell
   that blocks nobody, which could be in an aisle, and avoid the bay row until their slot.

### Phase 3 — Small stores

1. **Easy (1 robot)**: exact or beam search over sequences of stops (pick type X / load truck T)
   across both trucks' known orders, including orders visible while a truck is away. Target
   ~180+.
2. **Medium (3 robots)**: the same search per robot inside the Phase 2 assignment, plus
   avoiding conflicts on the shared row.
3. **Speculative picks**: an idle robot with an empty inventory picks common item types for
   orders not yet announced. Test carefully: items can't be dropped.

### Phase 4 — Tuning and robustness

1. Per-store parameters (`HORIZON`, `ROW_TAX`, `STAGE_MARGIN`, staging set size, job size)
   tuned on simulator seeds, then confirmed on the CLI suites.
2. Keep each round under ~0.2 s for network margin (now ~7 ms on Nightmare), so heavier
   search is affordable.
3. Fuzz the bot against odd states (missing order, `null` orders, truck `leaving`) so it never
   crashes or times out.

### Phase 5 — Using online games

- Ranked games use private scenarios. The leaderboard keeps the best game, so after a real
  improvement, play each affected store a few times (scores vary ±30 by seed on Nightmare).
  Stay well within 50/day and only replay after a measured improvement.
- Log every online game in the table above with the commit it ran.

### Network domains that would help

| Domain | Why |
|---|---|
| `grocerybot.no` | Already allowed: CLI, games, rules |
| `github.com`, `api.github.com` | Already working: push this repo |
| `pypi.org`, `files.pythonhosted.org` | Default-allowed: e.g. `numpy` for faster distance tables if needed (would also need installing wherever the bot runs) |
| `arxiv.org` | Papers on multi-agent path finding (PIBT, LaCAM, windowed hierarchical cooperative A* (WHCA*), MAPF with pickup and delivery) |
| `movingai.com` | MAPF benchmark maps and references |
| `raw.githubusercontent.com` | Read reference implementations of PIBT/LaCAM (ideas only; no code copied without a compatible license) |
