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
