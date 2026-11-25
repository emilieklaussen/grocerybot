//! Grocery Bot in Rust: a port of bot.py (same planners, same knobs).
//!
//! Stdout carries protocol JSON only; diagnostics go to stderr.
//! Uses only the public game_state; keeps per-game memory between rounds.
//! Live paths only: lookahead planner (1-3 bots), regret-insertion assignment plus
//! prioritized space-time A* with randomized priority orders (4+ bots).

use serde_json::{json, Value};
use std::cell::RefCell;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::io::{self, BufRead, Write};
use std::rc::Rc;
use std::time::Instant;

const CAPACITY: i32 = 3;
const NT: usize = 48; // max item types
const MAXTR: usize = 16; // max trucks
const INF: f64 = f64::INFINITY;
const UNREACH: u16 = u16::MAX;
type TC = [i16; NT]; // counts per item type

fn tune_f(name: &str, d: f64) -> f64 {
    std::env::var(format!("GB_{name}")).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}
fn tune_i(name: &str, d: i64) -> i64 {
    std::env::var(format!("GB_{name}")).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

#[derive(Clone)]
struct Cfg {
    horizon: i32,
    max_exp: usize,
    stage_margin: f64,
    stage_cells: usize,
    row_tax: f64,
    hz_fix: f64, // HZ_FIX: A* prefers a cheaper over-horizon partial path (default on for 20+ bots: +21.6, 32 seeds)
    round_budget: f64,
    assign_budget: f64,
    pp_tries: usize,
    pp_min_bots: usize,
    pp_budget: f64,
    multi_solo: usize,
    close_w: f64,
    central_park: bool,
    game_limit: f64,
    big_budget: f64,
    truck_w: f64,
    zone_park: bool,
    stage_near: bool,
    load_w: f64,
    travel: f64,
    ready_pad: f64,
    urgent_k: f64,
}

impl Cfg {
    /// Per-store settings, keyed by fleet size (each store has a fixed fleet).
    fn new(bot_count: usize) -> Cfg {
        Cfg {
            horizon: tune_i("HORIZON", 18) as i32,
            max_exp: tune_i("EXPANSIONS", 4000) as usize,
            stage_margin: tune_f("MARGIN", if bot_count >= 20 { 2.0 } else { 14.0 }), // Nightmare: wait off the bay row until the truck is 2 rounds out (+31.4 with TRAFFIC)
            stage_cells: tune_i("STAGE_CELLS", 12) as usize,
            hz_fix: tune_f("HZ_FIX", if bot_count >= 20 { 1.0 } else { 0.0 }),
            row_tax: tune_f("ROW_TAX", if bot_count >= 20 { 0.0 } else { 0.5 }), // Nightmare: one-way row instead (ROW_DIR)
            round_budget: tune_f("ROUND_BUDGET", 0.9),
            assign_budget: tune_f("ASSIGN_BUDGET", if bot_count >= 20 { 0.03 } else { 0.15 }), // Rust LNS converges fast on Nightmare
            pp_tries: tune_i("PP_TRIES", 16) as usize, // Rust affords 4x the Python tries (+12 on Nightmare)
            pp_min_bots: tune_i("PP_MIN_BOTS", 3) as usize, // Medium/Hard/Expert gains (Rust, 32 seeds)
            pp_budget: tune_f("PP_BUDGET", 0.35),
            multi_solo: tune_i("MULTI_SOLO", 0) as usize, // Medium: fleet planner + priority orders beat dedicated trucks (+9.8, +8.7)
            close_w: tune_f("CLOSE_W", if bot_count >= 10 { 1.0 } else { 0.0 }),
            central_park: tune_i("CENTRAL_PARK", if bot_count >= 10 { 1 } else { 0 }) != 0,
            game_limit: if bot_count >= 20 { 300.0 } else { 120.0 },
            big_budget: tune_f("BIG_BUDGET", if bot_count >= 20 { 2.5 } else { 1.0 }),
            truck_w: tune_f("TRUCK_W", 0.0),
            zone_park: tune_i("ZONE_PARK", 0) != 0,
            stage_near: tune_i("STAGE_NEAR", 0) != 0,
            load_w: tune_f("LOAD_W", 0.0),
            travel: tune_f("TRAVEL", 1.0),
            ready_pad: tune_f("READY_PAD", 0.0),
            urgent_k: tune_f("URGENT_K", -1.0),
        }
    }
}

fn rank_w(rank: i32) -> f64 {
    match rank {
        0 => *RANK_W0,
        1 => 2.0,
        2 => 1.5,
        3 => 0.5,
        4 => 0.2,
        _ => 1.0,
    }
}

/// STOCKERS="b:t,b:t": bot b holds the 3 item types stored farthest from truck t and waits near t.
fn stocker_of(b: usize) -> Option<usize> {
    let v = std::env::var("GB_STOCKERS").ok()?;
    for part in v.split(',') {
        let mut it = part.split(':');
        let bb: usize = it.next()?.trim().parse().ok()?;
        let tt: usize = it.next()?.trim().parse().ok()?;
        if bb == b {
            return Some(tt);
        }
    }
    None
}

fn log(msg: &str) {
    eprintln!("{msg}");
}

// ---------- small RNG (xorshift64*) ----------

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545F4914F6CDD1D)
    }
    fn random(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn randrange(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn randint(&mut self, a: i64, b: i64) -> i64 {
        a + (self.next() % ((b - a + 1) as u64)) as i64
    }
    fn sample(&mut self, n: usize, k: usize) -> Vec<usize> {
        let mut idx: Vec<usize> = (0..n).collect();
        for i in 0..k {
            let j = i + self.randrange(n - i);
            idx.swap(i, j);
        }
        idx.truncate(k);
        idx
    }
}

// ---------- store layout ----------

const MOVES: [(i32, i32, &str); 4] = [(0, -1, "move_up"), (0, 1, "move_down"), (-1, 0, "move_left"), (1, 0, "move_right")];

struct Store {
    w: i32,
    h: i32,
    n: usize,
    walk: Vec<bool>,
    nbrs: Vec<Vec<u16>>,
    item_ids: Vec<String>,
    item_ix: HashMap<String, usize>,
    access: Vec<Vec<u16>>,          // per item; empty if unreachable
    items_by_type: Vec<Vec<usize>>, // accessible items per type
    type_ix: HashMap<String, u8>,
    truck_ix: HashMap<i64, usize>,
    truck_ids: Vec<i64>,
    load_cells: Vec<Vec<u16>>,
    load_mask: Vec<bool>,
    spawn: Option<u16>,
    parking: Vec<u16>,
    parking_mask: Vec<bool>,
    load_row: Vec<bool>,
    roww: Vec<bool>, // ROW_W: cells whose horizontal moves cost extra in the distance table
    aisle_of: Vec<i16>, // aisle index of walkable cells in shelf rows, -1 elsewhere
    vdir: Vec<i8>,      // AISLE_DIR: allowed vertical direction in aisle cells (+1 down, -1 up, 0 free)
    circ: Vec<(u16, u16)>, // CIRCULATE: one-way aisle segments away from the bay row: (entry, exit)
    traffic: Vec<u16>,     // TRAFFIC: extra cost of a step out of cell c in direction d (index c*4+d)
    visits: Vec<f32>,      // planned visits per cell (last round's paths), for the A*-only spread cost
    cross: Vec<bool>,      // cells of one-cell-high cross rows (CROSS_DIR)
    row_dir: i32,          // ROW_DIR: one-way bay row (-1 westbound; default for 20+ bots)
    seg_of: Vec<i16>,      // segment index of a cell, -1 if none
    dir_pen: u16,
    n_aisles: usize,
    central_park: Vec<u16>,
    central_mask: Vec<bool>,
    staging: Vec<Vec<u16>>,
    staging_mask: Vec<Vec<bool>>,
    zone_goals: Vec<Vec<u16>>, // per aisle segment: the parking cells at its ends
    dist: Vec<u16>, // all pairs, row = source
    set_cache: RefCell<HashMap<Vec<u16>, Rc<Vec<u16>>>>,
}

fn pt(v: &Value) -> (i32, i32) {
    (v[0].as_i64().unwrap_or(0) as i32, v[1].as_i64().unwrap_or(0) as i32)
}

impl Store {
    fn new(state: &Value, cfg: &Cfg) -> Store {
        let grid = &state["grid"];
        let w = grid["width"].as_i64().unwrap() as i32;
        let h = grid["height"].as_i64().unwrap() as i32;
        let n = (w * h) as usize;
        let mut walk = vec![true; n];
        for wl in grid["walls"].as_array().unwrap() {
            let (x, y) = pt(wl);
            walk[(y * w + x) as usize] = false;
        }
        let items = state["items"].as_array().unwrap();
        for it in items {
            let (x, y) = pt(&it["position"]);
            walk[(y * w + x) as usize] = false;
        }
        let cell = |x: i32, y: i32| -> Option<u16> {
            if x < 0 || y < 0 || x >= w || y >= h || !walk[(y * w + x) as usize] {
                None
            } else {
                Some((y * w + x) as u16)
            }
        };
        let mut nbrs = vec![Vec::new(); n];
        for c in 0..n {
            if !walk[c] {
                continue;
            }
            let (x, y) = (c as i32 % w, c as i32 / w);
            for (dx, dy, _) in MOVES {
                if let Some(nc) = cell(x + dx, y + dy) {
                    nbrs[c].push(nc);
                }
            }
        }
        let mut type_names: Vec<String> = items.iter().map(|i| i["type"].as_str().unwrap().to_string()).collect();
        type_names.sort();
        type_names.dedup();
        let type_ix: HashMap<String, u8> = type_names.iter().enumerate().map(|(k, t)| (t.clone(), k as u8)).collect();
        let mut item_ids = Vec::new();
        let mut item_ix = HashMap::new();
        let mut access = Vec::new();
        let mut items_by_type = vec![Vec::new(); NT];
        for it in items {
            let (x, y) = pt(&it["position"]);
            let cells: Vec<u16> = [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)].iter().filter_map(|&(a, b)| cell(a, b)).collect();
            let k = item_ids.len();
            let id = it["id"].as_str().unwrap().to_string();
            item_ix.insert(id.clone(), k);
            item_ids.push(id);
            if !cells.is_empty() {
                items_by_type[type_ix[it["type"].as_str().unwrap()] as usize].push(k);
            }
            access.push(cells);
        }
        let mut truck_ix = HashMap::new();
        let mut truck_ids = Vec::new();
        let mut load_cells = Vec::new();
        let mut load_mask = vec![false; n];
        for (k, t) in state["trucks"].as_array().unwrap().iter().enumerate() {
            let id = t["id"].as_i64().unwrap();
            truck_ix.insert(id, k);
            truck_ids.push(id);
            let cells: Vec<u16> = t["load_cells"].as_array().unwrap().iter().map(|c| {
                let (x, y) = pt(c);
                (y * w + x) as u16
            }).collect();
            for &c in &cells {
                load_mask[c as usize] = true;
            }
            load_cells.push(cells);
        }
        let spawn = if state["round"].as_i64() == Some(0) {
            let (x, y) = pt(&state["bots"][0]["position"]);
            Some((y * w + x) as u16)
        } else {
            None
        };
        let mut st = Store {
            w, h, n, walk, nbrs, item_ids, item_ix, access, items_by_type, type_ix, truck_ix, truck_ids, load_cells,
            load_mask, spawn,
            parking: vec![], parking_mask: vec![], load_row: vec![], central_park: vec![], central_mask: vec![],
            staging: vec![], staging_mask: vec![], zone_goals: vec![], dist: vec![], set_cache: RefCell::new(HashMap::new()), roww: vec![], aisle_of: vec![], n_aisles: 0, vdir: vec![], dir_pen: 0, circ: vec![], seg_of: vec![], traffic: vec![], visits: vec![], cross: vec![], row_dir: 0,
        };
        // Aisles: runs of walkable cells in rows that hold shelves, numbered by column (same columns in
        // every shelf row); cross rows and the bay row belong to no aisle.
        {
            let mut shelf_row = vec![false; h as usize];
            for item in state["items"].as_array().unwrap() {
                let (_, y) = pt(&item["position"]);
                shelf_row[y as usize] = true;
            }
            let mut col_group = vec![-1i16; w as usize];
            let mut ng = 0i16;
            if let Some(y0) = (0..h as usize).find(|&y| shelf_row[y]) {
                let mut x = 0;
                while x < w {
                    if st.walk[(y0 as i32 * w + x) as usize] {
                        while x < w && st.walk[(y0 as i32 * w + x) as usize] {
                            col_group[x as usize] = ng;
                            x += 1;
                        }
                        ng += 1;
                    } else {
                        x += 1;
                    }
                }
            }
            st.aisle_of = (0..n).map(|c| {
                let (x, y) = ((c as i32) % w, (c as i32) / w);
                if st.walk[c] && shelf_row[y as usize] { col_group[x as usize] } else { -1 }
            }).collect();
            st.n_aisles = ng as usize;
            // AISLE_DIR: one-way aisles for a circular flow. 1-wide aisles alternate down / up; in a wider
            // aisle the left lane runs down and the right lane up.
            let pen = tune_i("AISLE_DIR", 0);
            if pen > 0 {
                st.dir_pen = pen as u16;
                let mut groups: Vec<(i32, i32)> = vec![];
                for x in 0..w {
                    let g = col_group[x as usize];
                    if g < 0 { continue; }
                    if groups.len() <= g as usize { groups.push((x, x)); } else { groups[g as usize].1 = x; }
                }
                let mut single = 0;
                let mut col_dir = vec![0i8; w as usize];
                for &(x0, x1) in &groups {
                    if x0 == x1 {
                        col_dir[x0 as usize] = if single % 2 == 0 { 1 } else { -1 };
                        single += 1;
                    } else {
                        col_dir[x0 as usize] = 1;
                        col_dir[x1 as usize] = -1;
                    }
                }
                if tune_i("AISLE_FLIP", 0) == 1 {
                    col_dir.iter_mut().for_each(|d| *d = -*d);
                }
                if tune_i("AISLE_PAT", 0) == 1 {
                    // AISLE_PAT=1: circulation matched to the westbound bay row. The westmost 1-wide aisle runs
                    // down, every other 1-wide aisle up; 2-wide aisles run down on the left lane, up on the right.
                    let first_single = groups.iter().find(|g| g.0 == g.1).map(|g| g.0).unwrap_or(-1);
                    for &(x0, x1) in &groups {
                        if x0 == x1 {
                            col_dir[x0 as usize] = if x0 == first_single { 1 } else { -1 };
                        } else {
                            col_dir[x0 as usize] = 1;
                            col_dir[x1 as usize] = -1;
                        }
                    }
                }
                let ymax = tune_i("AISLE_YMAX", 999) as i32;
                st.vdir = (0..n).map(|c| if st.aisle_of[c] >= 0 && (c as i32 / w) < ymax { col_dir[(c as i32 % w) as usize] } else { 0 }).collect();
                // Circulation segments: vertical runs of one-way aisle cells whose top is not next to the
                // bay row. Entry/exit follow the lane direction.
                st.seg_of = vec![-1; n];
                for x in 0..w {
                    let d = col_dir[x as usize];
                    if d == 0 { continue; }
                    let mut y = 0;
                    while y < h {
                        let c = (y * w + x) as usize;
                        if st.walk[c] && st.vdir[c] != 0 {
                            let y0 = y;
                            while y < h && st.walk[(y * w + x) as usize] && st.vdir[(y * w + x) as usize] != 0 { y += 1; }
                            let y1 = y - 1;
                            let lrows: Vec<i32> = (0..n).filter(|&c| st.load_mask[c]).map(|c| c as i32 / w).collect();
                            if y0 >= 1 && lrows.contains(&(y0 - 1)) { continue; }
                            let (top, bot) = ((y0 * w + x) as u16, (y1 * w + x) as u16);
                            let k = st.circ.len() as i16;
                            for yy in y0..=y1 { st.seg_of[(yy * w + x) as usize] = k; }
                            st.circ.push(if d > 0 { (top, bot) } else { (bot, top) });
                        } else {
                            y += 1;
                        }
                    }
                }
            }
        }
        // ROW_W: walking along the bay row costs ROW_W per step in the distance table.
        if tune_i("ROW_W", 1) > 1 {
            let rows: Vec<i32> = (0..n).filter(|&c| st.load_mask[c]).map(|c| c as i32 / w).collect();
            st.roww = (0..n).map(|c| st.walk[c] && rows.contains(&(c as i32 / w))).collect();
        }
        // All-pairs distances.
        let mut dist = vec![UNREACH; n * n];
        for s in 0..n {
            if st.walk[s] {
                let row = if st.vdir.is_empty() { st.bfs(&[s as u16]) } else { st.dijkstra(&[s as u16], true) };
                dist[s * n..(s + 1) * n].copy_from_slice(&row);
            }
        }
        st.dist = dist;
        let nb = state["bots"].as_array().unwrap().len();
        // Parking keeps idle bots off the bay row and the row in front of it.
        let load_rows: Vec<i32> = (0..n).filter(|&c| st.load_mask[c]).map(|c| c as i32 / w).collect();
        let near = |y: i32| load_rows.iter().any(|&r| (y - r).abs() <= 1);
        let mut access_mask = vec![false; n];
        for cells in &st.access {
            for &c in cells {
                access_mask[c as usize] = true;
            }
        }
        let walk_cells: Vec<u16> = (0..n).filter(|&c| st.walk[c]).map(|c| c as u16).collect();
        // NOCUT (CARVS waiting points): articulation points of the walkable grid (cells whose occupation
        // disconnects the floor) are never used for parking or staging.
        let cut: Vec<bool> = if tune_i("NOCUT", 0) == 1 {
            let mut disc = vec![u32::MAX; n];
            let mut low = vec![0u32; n];
            let mut ap = vec![false; n];
            let mut timer = 0u32;
            for &root in &walk_cells {
                if disc[root as usize] != u32::MAX { continue; }
                // iterative DFS: (node, parent, next neighbour index)
                let mut stack: Vec<(u16, i32, usize)> = vec![(root, -1, 0)];
                disc[root as usize] = timer; low[root as usize] = timer; timer += 1;
                let mut root_children = 0;
                while let Some(&mut (v, parent, ref mut i)) = stack.last_mut() {
                    let nb_v = &st.nbrs[v as usize];
                    if *i < nb_v.len() {
                        let u = nb_v[*i];
                        *i += 1;
                        if disc[u as usize] == u32::MAX {
                            disc[u as usize] = timer; low[u as usize] = timer; timer += 1;
                            if parent < 0 { root_children += 1; }
                            stack.push((u, v as i32, 0));
                        } else if u as i32 != parent {
                            low[v as usize] = low[v as usize].min(disc[u as usize]);
                        }
                    } else {
                        stack.pop();
                        if let Some(&(pv, _, _)) = stack.last() {
                            low[pv as usize] = low[pv as usize].min(low[v as usize]);
                            if stack.len() > 1 && low[v as usize] >= disc[pv as usize] {
                                ap[pv as usize] = true;
                            }
                        }
                    }
                }
                if root_children > 1 { ap[root as usize] = true; }
            }
            ap
        } else {
            vec![false; n]
        };
        // NOTHIN: no parking on a one-cell-high cross row (a fully walkable row between two shelf rows):
        // parked bots there block the junctions of every aisle with the only lateral corridor.
        let full = |y: i32| y > 0 && y < st.h - 1 && (1..w - 1).all(|x| st.walk[(y * w + x) as usize]);
        let thin = |y: i32| tune_i("NOTHIN", 0) == 1 && full(y) && !full(y - 1) && !full(y + 1);
        let thin_row = |y: i32| full(y) && !full(y - 1) && !full(y + 1);
        // One-way westbound bay row on Nightmare: +16.7 (32 seeds) with ROW_TAX 0.
        st.row_dir = tune_i("ROW_DIR", if nb >= 20 { -1 } else { 0 }) as i32;
        st.cross = (0..n).map(|c| st.walk[c] && thin_row(c as i32 / w)).collect();
        let mut parking: Vec<u16> = walk_cells.iter().copied().filter(|&c| !near(c as i32 / w) && !access_mask[c as usize] && !cut[c as usize] && !thin(c as i32 / w)).collect();
        if parking.len() < nb + 4 {
            parking = walk_cells.iter().copied().filter(|&c| !near(c as i32 / w)).collect();
            if parking.is_empty() {
                parking = walk_cells.clone();
            }
        }
        st.load_row = (0..n).map(|c| st.walk[c] && load_rows.contains(&(c as i32 / w))).collect();
        // NOROWPICK: never pick while standing on the bay row when the shelf has another access cell.
        if tune_i("NOROWPICK", 0) == 1 {
            for k in 0..st.access.len() {
                let off: Vec<u16> = st.access[k].iter().copied().filter(|&c| !st.load_row[c as usize]).collect();
                if !off.is_empty() {
                    st.access[k] = off;
                }
            }
        }
        // CORRIDOR_PICK: 1 = pick from a corridor cell (a cell with open cells left or right, i.e. not inside a
        // 1-wide aisle) when the shelf has one; 2 = also never from the bay row when another cell exists.
        let cp = tune_i("CORRIDOR_PICK", 0);
        if cp > 0 {
            let narrow = |c: usize| {
                let x = c as i32 % w;
                let open = |xx: i32| xx >= 0 && xx < w && st.walk[(c as i32 - x + xx) as usize];
                !open(x - 1) && !open(x + 1)
            };
            for k in 0..st.access.len() {
                let off: Vec<u16> = st.access[k].iter().copied().filter(|&c| !narrow(c as usize) && !(cp == 2 && st.load_row[c as usize])).collect();
                if !off.is_empty() {
                    st.access[k] = off;
                }
            }
        }
        // Idle bots wait centrally: smallest summed distance to a sample of shelf-side cells
        // (Ichoua, Gendreau & Potvin, Transp. Sci. 2006), not in the outermost columns.
        let mut access_all: Vec<u16> = (0..n).filter(|&c| access_mask[c]).map(|c| c as u16).collect();
        access_all.sort_by_key(|&c| (c as i32 % w, c as i32 / w));
        let step = std::cmp::max(1, access_all.len() / 40);
        let sample: Vec<u16> = access_all.iter().copied().step_by(step).collect();
        let xs: Vec<i32> = walk_cells.iter().map(|&c| c as i32 % w).collect();
        let (minx, maxx) = (*xs.iter().min().unwrap(), *xs.iter().max().unwrap());
        let mut inner: Vec<u16> = parking.iter().copied().filter(|&c| {
            let x = c as i32 % w;
            minx + 1 < x && x < maxx - 1
        }).collect();
        if inner.is_empty() {
            inner = parking.clone();
        }
        let score = |c: u16| -> u32 {
            sample.iter().map(|&a| {
                let d = st.dist[a as usize * n + c as usize];
                if d == UNREACH { 99 } else { d as u32 }
            }).sum()
        };
        inner.sort_by_key(|&c| (score(c), c as i32 % w, c as i32 / w));
        inner.truncate(std::cmp::max(4, 2 * nb));
        st.central_mask = vec![false; n];
        for &c in &inner {
            st.central_mask[c as usize] = true;
        }
        st.central_park = inner;
        st.central_park.sort();
        st.parking_mask = vec![false; n];
        for &c in &parking {
            st.parking_mask[c as usize] = true;
        }
        // Staging: the parking cells closest to each truck's load cells. With STAGE_NEAR, any cell
        // off the bay row that is not in a 1-wide aisle (e.g. the top of a 2-wide aisle), so
        // carriers wait a few steps from the bay instead of at the cross row.
        let narrow = |c: usize| {
            let x = c as i32 % w;
            let open = |xx: i32| xx >= 0 && xx < w && st.walk[(c as i32 - x + xx) as usize];
            !open(x - 1) && !open(x + 1)
        };
        let stage_pool: Vec<u16> = if cfg.stage_near {
            walk_cells.iter().copied().filter(|&c| !st.load_row[c as usize] && !narrow(c as usize) && Some(c) != st.spawn && !cut[c as usize]).collect()
        } else {
            parking.clone()
        };
        for k in 0..st.load_cells.len() {
            let d = st.bfs(&st.load_cells[k].clone());
            let mut ranked: Vec<u16> = stage_pool.iter().copied().filter(|&c| d[c as usize] != UNREACH).collect();
            ranked.sort_by_key(|&c| (d[c as usize], c as i32 % w, c as i32 / w));
            ranked.truncate(cfg.stage_cells);
            ranked.sort();
            let mut mask = vec![false; n];
            for &c in &ranked {
                mask[c as usize] = true;
            }
            st.staging.push(ranked);
            st.staging_mask.push(mask);
        }
        // Aisle segments: connected shelf-side cells in rows that hold shelves (a cross row
        // splits a column into two segments). Each segment's goal cells are the parking cells
        // closest to it, i.e. its ends.
        let mut shelf_row = vec![false; h as usize];
        for it in items {
            shelf_row[pt(&it["position"]).1 as usize] = true;
        }
        let in_aisle: Vec<bool> = (0..n).map(|c| access_mask[c] && shelf_row[c / w as usize]).collect();
        let mut comp = vec![usize::MAX; n];
        let mut segs: Vec<Vec<u16>> = vec![];
        for c0 in 0..n {
            if !in_aisle[c0] || comp[c0] != usize::MAX {
                continue;
            }
            let k = segs.len();
            let mut cells = vec![c0 as u16];
            comp[c0] = k;
            let mut i = 0;
            while i < cells.len() {
                let c = cells[i] as usize;
                for &nb in &st.nbrs[c] {
                    if in_aisle[nb as usize] && comp[nb as usize] == usize::MAX {
                        comp[nb as usize] = k;
                        cells.push(nb);
                    }
                }
                i += 1;
            }
            cells.sort();
            segs.push(cells);
        }
        segs.sort_by_key(|s| s.iter().map(|&c| (c as i32 % w, c as i32 / w)).min().unwrap());
        for seg in &segs {
            let d = st.bfs(seg);
            let mut ranked: Vec<u16> = parking.iter().copied().filter(|&c| d[c as usize] != UNREACH).collect();
            ranked.sort_by_key(|&c| (d[c as usize], c as i32 % w, c as i32 / w));
            ranked.truncate(3);
            ranked.sort();
            st.zone_goals.push(ranked);
        }
        st.parking = parking;
        st
    }

    fn type_of(&mut self, name: &str) -> u8 {
        if let Some(&k) = self.type_ix.get(name) {
            return k;
        }
        let k = self.type_ix.len() as u8;
        self.type_ix.insert(name.to_string(), k);
        k
    }

    /// Cost of one step a -> b in the distance table (ROW_W bay-row weight, AISLE_DIR wrong-way penalty).
    fn step_w(&self, a: u16, b: u16) -> u16 {
        let mut wgt = 1u16;
        if !self.roww.is_empty() && self.roww[a as usize] && self.roww[b as usize] {
            wgt = tune_i("ROW_W", 1) as u16;
        }
        if !self.vdir.is_empty() {
            let mut d = self.vdir[a as usize];
            if d == 0 && *AISLE_PAT_ON {
                d = self.vdir[b as usize]; // entering a one-way aisle from a corridor row
            }
            let dy = (b as i32 / self.w) - (a as i32 / self.w);
            if d != 0 && dy != 0 && dy != d as i32 {
                wgt += self.dir_pen;
            }
        }
        if !self.traffic.is_empty() {
            wgt += self.traffic[a as usize * 4 + Store::dir_of(self.w, a, b)];
        }
        // CROSS_DIR: one-way one-cell-high cross rows (fully open rows between shelf rows).
        if *CROSS_DIR != 0 && !self.cross.is_empty() && self.cross[a as usize] && self.cross[b as usize] {
            let dx = b as i32 - a as i32;
            if dx.abs() == 1 && dx != *CROSS_DIR {
                wgt += *ROW_DIR_PEN;
            }
        }
        // ROW_DIR: one-way bay row (+1 eastbound, -1 westbound); a step against it costs ROW_DIR_PEN.
        if self.row_dir != 0 && !self.load_row.is_empty() && self.load_row[a as usize] && self.load_row[b as usize] {
            let dx = b as i32 - a as i32;
            let x = (a as i32 % self.w).min(b as i32 % self.w);
            // ROW_SPLIT=xm (with ROW_DIR=s): cells west of xm flow s, cells from xm on flow -s
            // (s=+1: both halves flow inward to xm; s=-1: outward to the ends).
            let want = if *ROW_SPLIT > 0 { if x < *ROW_SPLIT { self.row_dir } else { -self.row_dir } } else { self.row_dir };
            if dx != want && x >= *ROW_X0 && x < *ROW_X1 {
                wgt += *ROW_DIR_PEN;
            }
        }
        wgt
    }

    /// Direction index of a step a -> b: 0 up, 1 down, 2 left, 3 right.
    fn dir_of(w: i32, a: u16, b: u16) -> usize {
        let d = b as i32 - a as i32;
        if d == -w { 0 } else if d == w { 1 } else if d == -1 { 2 } else { 3 }
    }

    /// TRAFFIC (Chen et al. AAAI 2024, congestion-aware guide paths): rebuild the distance table with
    /// step costs that grow with the robots' planned flow: f_w per planned visit of the target cell and
    /// c_w per planned move in the opposite direction on the same edge.
    fn set_traffic(&mut self, paths: &[Vec<u16>], horizon: usize, f_w: f64, c_w: f64) {
        let n = self.n;
        let mut visits = vec![0.0f64; n];
        let mut moves = vec![0.0f64; n * 4];
        for path in paths {
            for i in 1..path.len().min(horizon + 1) {
                visits[path[i] as usize] += 1.0;
                if path[i] != path[i - 1] {
                    moves[path[i - 1] as usize * 4 + Store::dir_of(self.w, path[i - 1], path[i])] += 1.0;
                }
            }
        }
        self.visits = visits.iter().map(|&v| v as f32).collect();
        let mut tr = vec![0u16; n * 4];
        for a in 0..n {
            for &b in &self.nbrs[a] {
                let d = Store::dir_of(self.w, a as u16, b);
                let back = Store::dir_of(self.w, b, a as u16);
                let x = f_w * visits[b as usize] + c_w * moves[b as usize * 4 + back];
                tr[a * 4 + d] = x.round().min(200.0) as u16;
            }
        }
        // PLAN_TK: the distance table (task assignment) sees the traffic costs scaled by PLAN_TK; the path
        // search (step_w at run time) keeps them unscaled.
        let k = *PLAN_TK;
        self.traffic = if (k - 1.0).abs() > 1e-9 { tr.iter().map(|&x| ((x as f64) * k).round().min(400.0) as u16).collect() } else { tr.clone() };
        let mut dist = vec![UNREACH; n * n];
        for s in 0..n {
            if self.walk[s] {
                let row = self.dijkstra(&[s as u16], true);
                dist[s * n..(s + 1) * n].copy_from_slice(&row);
            }
        }
        self.dist = dist;
        self.traffic = tr;
        self.set_cache.borrow_mut().clear();
    }

    /// Dijkstra with step_w. forward: distances from sources; else distances to sources.
    fn dijkstra(&self, sources: &[u16], forward: bool) -> Vec<u16> {
        let mut dist = vec![UNREACH; self.n];
        let mut heap = BinaryHeap::new();
        for &s in sources {
            dist[s as usize] = 0;
            heap.push(std::cmp::Reverse((0u16, s)));
        }
        while let Some(std::cmp::Reverse((d, c))) = heap.pop() {
            if d > dist[c as usize] {
                continue;
            }
            for &nb in &self.nbrs[c as usize] {
                let wgt = if forward { self.step_w(c, nb) } else { self.step_w(nb, c) };
                let nd = d.saturating_add(wgt);
                if nd < dist[nb as usize] {
                    dist[nb as usize] = nd;
                    heap.push(std::cmp::Reverse((nd, nb)));
                }
            }
        }
        dist
    }

    fn bfs(&self, sources: &[u16]) -> Vec<u16> {
        if !self.vdir.is_empty() || !self.traffic.is_empty() {
            // Directed: distances from each cell TO the sources (used for goal sets and heuristics).
            return self.dijkstra(sources, false);
        }
        if !self.roww.is_empty() {
            // Dijkstra with ROW_W-cost moves along the bay row.
            let rw = tune_i("ROW_W", 1) as u16;
            let mut dist = vec![UNREACH; self.n];
            let mut heap = BinaryHeap::new();
            for &s in sources {
                dist[s as usize] = 0;
                heap.push(std::cmp::Reverse((0u16, s)));
            }
            while let Some(std::cmp::Reverse((d, c))) = heap.pop() {
                if d > dist[c as usize] {
                    continue;
                }
                for &nb in &self.nbrs[c as usize] {
                    let wgt = if self.roww[c as usize] && self.roww[nb as usize] { rw } else { 1 };
                    let nd = d + wgt;
                    if nd < dist[nb as usize] {
                        dist[nb as usize] = nd;
                        heap.push(std::cmp::Reverse((nd, nb)));
                    }
                }
            }
            return dist;
        }
        let mut dist = vec![UNREACH; self.n];
        let mut q = VecDeque::new();
        for &s in sources {
            if dist[s as usize] == UNREACH {
                dist[s as usize] = 0;
                q.push_back(s);
            }
        }
        while let Some(c) = q.pop_front() {
            let d = dist[c as usize] + 1;
            for &nb in &self.nbrs[c as usize] {
                if dist[nb as usize] == UNREACH {
                    dist[nb as usize] = d;
                    q.push_back(nb);
                }
            }
        }
        dist
    }

    #[inline]
    fn d(&self, a: u16, b: u16) -> f64 {
        let v = self.dist[a as usize * self.n + b as usize];
        if v == UNREACH { INF } else { v as f64 }
    }

    fn dist_to_set(&self, goals: &[u16]) -> Rc<Vec<u16>> {
        let mut cache = self.set_cache.borrow_mut();
        if let Some(d) = cache.get(goals) {
            return d.clone();
        }
        if cache.len() > 5000 {
            cache.clear();
        }
        let d = Rc::new(self.bfs(goals));
        cache.insert(goals.to_vec(), d.clone());
        d
    }

    /// Distance to the nearest load cell of a truck, and that cell.
    fn d_load(&self, cell: u16, tr: usize) -> (f64, Option<u16>) {
        let mut best = (INF, None);
        for &lc in &self.load_cells[tr] {
            let v = self.d(cell, lc);
            if v < best.0 {
                best = (v, Some(lc));
            }
        }
        best
    }

    fn xy(&self, c: u16) -> (i32, i32) {
        (c as i32 % self.w, c as i32 / self.w)
    }

    fn here_truck(&self, p: u16) -> Option<usize> {
        (0..self.load_cells.len()).find(|&t| self.load_cells[t].contains(&p))
    }
}

#[inline]
fn hget(map: &[u16], c: u16) -> Option<f64> {
    let v = map[c as usize];
    if v == UNREACH { None } else { Some(v as f64) }
}

// ---------- reservations ----------

/// Who is where at each future step, and who steps into which cell when.
/// Moves resolve in bot ID order, so a bot can follow a lower-ID bot into the cell it
/// just left, but not a higher-ID one.
struct Res {
    spawn: Option<u16>,
    n: usize,
    tmax: usize,
    occ: Vec<i32>,
    enter: Vec<i32>,
    row1: Vec<bool>,
}

impl Res {
    fn new(spawn: Option<u16>, n: usize, horizon: i32) -> Res {
        let tmax = horizon as usize + 3;
        Res { spawn, n, tmax, occ: vec![-1; tmax * n], enter: vec![-1; tmax * n], row1: vec![] }
    }
    #[inline]
    fn can_be(&self, me: i32, c: u16, t: usize) -> bool {
        if Some(c) == self.spawn || t >= self.tmax || *NORES || (!self.row1.is_empty() && self.row1[c as usize]) || ASTAR_FREE.with(|f| f.get()) {
            return true;
        }
        let o = self.occ[t * self.n + c as usize];
        if o >= 0 && o != me {
            return false;
        }
        let e = self.enter[t * self.n + c as usize];
        e < 0 || e > me
    }
    #[inline]
    fn can_arrive(&self, me: i32, nc: u16, t: usize) -> bool {
        if Some(nc) == self.spawn || *NORES || (!self.row1.is_empty() && self.row1[nc as usize]) || ASTAR_FREE.with(|f| f.get()) {
            return true;
        }
        let o = self.occ[(t - 1) * self.n + nc as usize];
        o < 0 || o < me
    }
    fn add(&mut self, me: i32, path: &[u16], hold: i64, horizon: i32) {
        for (t, &c) in path.iter().enumerate() {
            if t < self.tmax {
                self.occ[t * self.n + c as usize] = me;
                if t > 0 && c != path[t - 1] {
                    self.enter[(t - 1) * self.n + c as usize] = me;
                }
            }
        }
        let end = path.len() as i64 - 1;
        let stop = std::cmp::min(end + hold, horizon as i64 + 2);
        for t in (end + 1)..=stop {
            if (t as usize) < self.tmax {
                self.occ[t as usize * self.n + path[end as usize] as usize] = me;
            }
        }
    }
}

// ---------- regret-insertion assignment ----------

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Stop {
    P { typ: u8, tr: u8, item: u16, cell: u16 },
    L { tr: u8 },
}

type Arr = [f64; MAXTR]; // arrival per truck, -1 = none

/// Item-to-bot assignment by regret-based marginal-cost insertion plus a little LNS.
/// After Chen, Alonso-Mora, Bai, Harabor & Stuckey, RA-L 2021 (arXiv:2110.14891).
/// Objective: sum over trucks of the round its last unit arrives, + ARRIVAL_W x every load
/// arrival, + UNASSIGNED per open unit. Last round's routes are the start.
struct Regret<'a> {
    st: &'a Store,
    ready: &'a [f64],
    cache: HashMap<(usize, Vec<Stop>), Rc<(Arr, f64)>>,
    pos: Vec<u16>,
    held: Vec<[i32; MAXTR]>,
    base_load: Vec<i32>,
    room: Vec<i32>,
    type_dist: HashMap<u8, Rc<Vec<u16>>>,
    routes: Vec<Vec<Stop>>,
    arrivals: Vec<Vec<f64>>, // [truck][bot], -1 = none
    open: Vec<(u8, u8)>,
    home: Vec<usize>, // each bot's home truck
    load_w: f64,
    truck_w: f64,     // cost of serving another truck (soft dedication)
    travel: f64,
    ready_pad: f64,
    urgent: Vec<Option<usize>>, // truck a bot must deliver to before any new pickup
    lc_map: Vec<usize>, // truck slot -> store truck whose load cells it uses (phantom slots map to their truck)
    tw: Vec<f64>,       // weight of each slot's completion time in the objective
    ph_from: usize,     // first phantom slot (= number of real trucks)
    ph_max: f64,        // phantom units are only inserted below this cost
    aisle_home: Vec<i16>, // each bot's home aisle (-1 = none)
    aisle_w: f64,         // AISLE_W: extra cost for a pick outside the bot's home aisle
    prev_units: Vec<Vec<(u8, u8)>>, // SWITCH_W: each bot's planned (truck, type) picks last round
    qarr: Vec<(usize, usize, f64)>, // Q_W: other bots' planned (bot, truck, arrival) from last round's routes
}

static UNASSIGNED: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("UNASSIGNED", 400.0));
static ARRIVAL_W: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("ARRIVAL_W", 0.1));
static DEFER: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("DEFER", 1e9));
static CONG: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("CONG", 0.0));
static CONG_OBJ: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("CONG_OBJ", 0.0));
static DOCK_W: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("DOCK_W", 0.0));
static URGENT_DOCKED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tune_i("URGENT_DOCKED", 0) == 1);
static IDLE_BONUS: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("IDLE_BONUS", 0.0));
static NORES: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tune_i("NORES", 0) == 1); // test only: ignore other bots
static NORES_ROW: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tune_i("NORES_ROW", 0) == 1); // test only
static ONEWAY: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("ONEWAY", 0.0));
static ONE_TRUCK: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tune_i("ONE_TRUCK", 0) == 1);
static TRAFFIC_AF: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("TRAFFIC_AF", 0.0));
static CROSS_DIR: std::sync::LazyLock<i32> = std::sync::LazyLock::new(|| tune_i("CROSS_DIR", 0) as i32);
static ROW_X0: std::sync::LazyLock<i32> = std::sync::LazyLock::new(|| tune_i("ROW_X0", 0) as i32);
static ROW_X1: std::sync::LazyLock<i32> = std::sync::LazyLock::new(|| tune_i("ROW_X1", 9999) as i32);
static TOUR_FULL: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tune_i("TOUR_FULL", 0) == 1);
static HOLD_W: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("HOLD_W", 0.0));
static EMPTY_ROW: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("EMPTY_ROW", 0.0));
thread_local! { static ASTAR_FREE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
thread_local! { static ASTAR_EMPTY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
static Q_W: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("Q_W", 0.0));
static QR_W: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("QR_W", 0.0));
static Q_WIN: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("Q_WIN", 2.0));
static BACK_PEN: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("BACK_PEN", 1.5));
static ROW_SPLIT: std::sync::LazyLock<i32> = std::sync::LazyLock::new(|| tune_i("ROW_SPLIT", 0) as i32);
static ROWBOOK: std::sync::LazyLock<i32> = std::sync::LazyLock::new(|| tune_i("ROWBOOK", 0) as i32);
static AISLE_PAT_ON: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tune_i("AISLE_PAT", 0) == 1);
static LC_HOLD: std::sync::LazyLock<i64> = std::sync::LazyLock::new(|| tune_i("LC_HOLD", 0) as i64);
static UNPL_FIX: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tune_i("UNPL_FIX", 0) == 1);
static SWITCH_W: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("SWITCH_W", 0.0));
static ASTAR_STATS: [std::sync::atomic::AtomicU64; 3] = [std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0), std::sync::atomic::AtomicU64::new(0)];
static PLAN_PURE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tune_i("PLAN_PURE", 0) == 1);
static PLAN_TK: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("PLAN_TK", 1.0));
static LC_PRE: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("LC_PRE", -1.0));
static ENDGAME: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tune_i("ENDGAME", 0) == 1);
static STAGE_F: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("STAGE_F", 1.0)); // carriers leave staging when ready <= STAGE_F x distance + MARGIN
static APPROACH_HOLD: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("APPROACH_HOLD", 1e9));
static NORES_URGENT: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tune_i("NORES_URGENT", 0) == 1);
static RANK_W0: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("RANK_W0", 4.0));
static LATE_SQ: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("LATE_SQ", 0.0));
static SPAWN_FIRST: std::sync::LazyLock<i64> = std::sync::LazyLock::new(|| tune_i("SPAWN_FIRST", 0));
static SPAWN_RELEASE: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| tune_i("SPAWN_RELEASE", 0) == 1);
static JIT: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("JIT", -1.0));
static JIT_F: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("JIT_F", 1.0));
static ROW_DIR_PEN: std::sync::LazyLock<u16> = std::sync::LazyLock::new(|| tune_i("ROW_DIR_PEN", 40) as u16);
static UNPL_C: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("UNPL_C", 1.6));
static EFF_W: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("EFF_W", 0.0));
static NEAREST: std::sync::LazyLock<usize> = std::sync::LazyLock::new(|| tune_i("NEAREST", 6) as usize);

impl<'a> Regret<'a> {
    fn stop_pos(&self, s: &Stop) -> u16 {
        match *s {
            Stop::P { cell, .. } => cell,
            Stop::L { tr } => self.st.load_cells[self.lc_map[tr as usize]][0],
        }
    }

    fn route(&mut self, bid: usize, stops: &[Stop]) -> Rc<(Arr, f64)> {
        let key = (bid, stops.to_vec());
        if let Some(h) = self.cache.get(&key) {
            return h.clone();
        }
        let st = self.st;
        let mut t = 0.0;
        let mut cur = self.pos[bid];
        let mut load = self.base_load[bid];
        let mut aboard = self.held[bid];
        let mut arr = [-1.0; MAXTR];
        let mut total = 0.0;
        let mut ok = true;
        let mut psum = [0.0f64; MAXTR];
        let mut pcnt = [0.0f64; MAXTR];
        for s in stops {
            match *s {
                Stop::P { tr, cell, .. } => {
                    psum[tr as usize] += t + st.d(cur, cell) * self.travel + 1.0;
                    pcnt[tr as usize] += 1.0;
                    // EFF_W: every planned step costs, so routes batch nearby picks (bot time is scarce).
                    total += *EFF_W / *ARRIVAL_W * (st.d(cur, cell) + 1.0);
                    t += st.d(cur, cell) * self.travel + 1.0;
                    cur = cell;
                    load += 1;
                    aboard[tr as usize] += 1;
                    if load > CAPACITY {
                        ok = false;
                        break;
                    }
                }
                Stop::L { tr } => {
                    let tr = tr as usize;
                    let (dd, lc) = st.d_load(cur, self.lc_map[tr]);
                    let Some(lc) = lc else {
                        ok = false;
                        break;
                    };
                    total += *EFF_W / *ARRIVAL_W * dd;
                    // TRAVEL: real paths run slower than BFS distance (traffic); READY_PAD: aim to be
                    // at the bay a few rounds before the truck is back.
                    t = f64::max(t + dd * self.travel, self.ready[tr] - self.ready_pad) + 1.0;
                    cur = lc;
                    load -= aboard[tr];
                    aboard[tr] = 0;
                    arr[tr] = t;
                    if *Q_W > 0.0 || *QR_W > 0.0 {
                        // Q_W: deliveries planned for the same truck at about the same time queue on the
                        // bay row; QR_W: any truck (the one-lane row is shared).
                        let mut q = 0.0;
                        for &(ob, otr, ot) in &self.qarr {
                            if ob == bid {
                                continue;
                            }
                            let dt = (ot - t).abs();
                            if otr == tr && dt <= *Q_WIN {
                                q += *Q_W;
                            } else if dt <= 1.0 {
                                q += *QR_W;
                            }
                        }
                        total += q / *ARRIVAL_W;
                    }
                    if *HOLD_W > 0.0 {
                        // HOLD_W: rounds a picked item rides before it is loaded cost bot capacity.
                        total += *HOLD_W / *ARRIVAL_W * (pcnt[tr] * t - psum[tr]);
                    }
                    psum[tr] = 0.0;
                    pcnt[tr] = 0.0;
                    // Each separate delivery costs LOAD_W extra (scaled into ARRIVAL_W units), so an
                    // order's items gather on fewer carriers that can all stand on the bay at docking.
                    total += t + self.load_w / *ARRIVAL_W;
                    if *DOCK_W > 0.0 && self.ready[tr] == 0.0 {
                        // DOCK_W: every delivery to a docked truck counts, not only the last one.
                        total += *DOCK_W / *ARRIVAL_W * t;
                    }
                }
            }
        }
        if ok && aboard.iter().any(|&n| n > 0) {
            ok = false;
        }
        let r = Rc::new((arr, if ok { total } else { INF }));
        self.cache.insert(key, r.clone());
        r
    }

    fn held_trucks(&self, bid: usize) -> Vec<usize> {
        (0..MAXTR).filter(|&t| self.held[bid][t] > 0).collect()
    }

    /// Load stops for carried items, in the order that minimises total arrival time.
    fn initial(&mut self, bid: usize) -> Vec<Stop> {
        let mut trucks = self.held_trucks(bid);
        if trucks.is_empty() {
            return vec![];
        }
        let orders: Vec<Vec<usize>> = if trucks.len() <= 3 {
            permutations(&trucks)
        } else {
            let ready = self.ready;
            trucks.sort_by(|a, b| ready[*a].partial_cmp(&ready[*b]).unwrap());
            vec![trucks]
        };
        let mut best = (INF, vec![]);
        for o in orders {
            if let Some(u) = self.urgent[bid] {
                if o[0] != u && o.contains(&u) {
                    continue;
                }
            }
            let stops: Vec<Stop> = o.iter().map(|&t| Stop::L { tr: t as u8 }).collect();
            let total = self.route(bid, &stops).1;
            if total < best.0 {
                best = (total, stops);
            }
        }
        best.1
    }

    /// Narrow aisle column of a cell (both side neighbours blocked), or None.
    fn aisle(&self, c: u16) -> Option<i32> {
        let st = self.st;
        let (x, _) = st.xy(c);
        let blocked = |xx: i32| xx < 0 || xx >= st.w || !st.walk[(c as i32 - x + xx) as usize];
        if blocked(x - 1) && blocked(x + 1) { Some(x) } else { None }
    }

    /// CONG: other bots in, or planning picks in, the same narrow aisle as `cell`.
    fn congestion(&self, bid: usize, cell: u16) -> f64 {
        let Some(ax) = self.aisle(cell) else { return 0.0 };
        let mut n = 0.0;
        for b in 0..self.routes.len() {
            if b == bid {
                continue;
            }
            let mut hit = self.aisle(self.pos[b]) == Some(ax);
            if !hit {
                hit = self.routes[b].iter().any(|s| matches!(s, Stop::P { cell: c, .. } if self.aisle(*c) == Some(ax)));
            }
            if hit {
                n += 1.0;
            }
        }
        n
    }

    /// AISLE_W cost of picking at `cell` for bot `bid` (0 inside its home aisle or on no aisle).
    fn aisle_pen(&self, bid: usize, cell: u16) -> f64 {
        if self.aisle_w <= 0.0 || self.aisle_home.is_empty() {
            return 0.0;
        }
        let a = self.st.aisle_of[cell as usize];
        if a >= 0 && a != self.aisle_home[bid] { self.aisle_w } else { 0.0 }
    }

    fn pick_cell(&self, bid: usize, typ: u8, prev: u16, nxt: Option<u16>, tr: usize) -> Option<(u16, u16)> {
        let st = self.st;
        let mut best = (INF, None);
        let cong = *CONG;
        for &item in &st.items_by_type[typ as usize] {
            for &cell in &st.access[item] {
                let a = st.d(prev, cell);
                let b = match nxt {
                    Some(nc) => st.d(cell, nc),
                    None => st.d_load(cell, self.lc_map[tr]).0,
                } + if cong > 0.0 { cong * self.congestion(bid, cell) } else { 0.0 }
                  + self.aisle_pen(bid, cell);
                if a + b < best.0 {
                    best = (a + b, Some((item as u16, cell)));
                }
            }
        }
        best.1
    }

    fn stop_cell(&self, bid: usize, stops: &[Stop], i: usize) -> u16 {
        if i == 0 { self.pos[bid] } else { self.stop_pos(&stops[i - 1]) }
    }

    fn objective_delta(&mut self, bid: usize, new_stops: &[Stop]) -> f64 {
        let old_stops = self.routes[bid].clone();
        let old = self.route(bid, &old_stops);
        let new = self.route(bid, new_stops);
        if new.1 == INF {
            return INF;
        }
        let mut delta = *ARRIVAL_W * (new.1 - old.1);
        for tr in 0..self.arrivals.len() {
            let (o, nw) = (old.0[tr], new.0[tr]);
            if o < 0.0 && nw < 0.0 {
                continue;
            }
            let mut others = 0.0f64;
            for (b, &a) in self.arrivals[tr].iter().enumerate() {
                if b != bid && a >= 0.0 && a > others {
                    others = a;
                }
            }
            delta += self.tw[tr] * (f64::max(others, nw.max(0.0)) - f64::max(others, o.max(0.0)));
        }
        delta
    }

    fn insertions(&self, bid: usize, unit: (u8, u8)) -> Vec<Vec<Stop>> {
        let (tr, typ) = unit;
        let stops = &self.routes[bid];
        let n = stops.len();
        let last_load: i64 = stops.iter().enumerate().filter(|(_, s)| **s == Stop::L { tr }).map(|(i, _)| i as i64).max().unwrap_or(-1);
        let mut out = Vec::new();
        let min_q1 = match self.urgent[bid] {
            // URGENT_DOCKED: picks for the urgent truck itself may still come before its load.
            Some(u) if *URGENT_DOCKED && u as u8 == tr => 0,
            Some(u) => stops.iter().position(|s| *s == Stop::L { tr: u as u8 }).map(|i| i + 1).unwrap_or(0),
            None => 0,
        };
        for q1 in min_q1..=n {
            let prev = self.stop_cell(bid, stops, q1);
            if (q1 as i64) <= last_load {
                let nxt = self.stop_pos(&stops[q1]);
                if let Some((item, cell)) = self.pick_cell(bid, typ, prev, Some(nxt), tr as usize) {
                    let mut v = stops.clone();
                    v.insert(q1, Stop::P { typ, tr, item, cell });
                    out.push(v);
                }
            } else {
                let nxt = if q1 < n { Some(self.stop_pos(&stops[q1])) } else { None };
                let Some((item, cell)) = self.pick_cell(bid, typ, prev, nxt, tr as usize) else { continue };
                let mut with_pick = stops.clone();
                with_pick.insert(q1, Stop::P { typ, tr, item, cell });
                let base = if last_load >= 0 {
                    with_pick.remove(last_load as usize);
                    q1
                } else {
                    q1 + 1
                };
                for q2 in base..=with_pick.len() {
                    let mut v = with_pick.clone();
                    v.insert(q2, Stop::L { tr });
                    out.push(v);
                }
            }
        }
        out
    }

    /// Best and second-best (delta, bid, new route) over the nearest bots with room.
    fn best_insertions(&mut self, unit: (u8, u8)) -> ((f64, Option<usize>, Vec<Stop>), (f64, Option<usize>)) {
        let (_tr, typ) = unit;
        let st = self.st;
        let to_type = match self.type_dist.get(&typ) {
            Some(d) => d.clone(),
            None => {
                let mut cells: Vec<u16> = st.items_by_type[typ as usize].iter().flat_map(|&i| st.access[i].iter().copied()).collect();
                cells.sort();
                cells.dedup();
                let d = if cells.is_empty() { Rc::new(vec![UNREACH; st.n]) } else { st.dist_to_set(&cells) };
                self.type_dist.insert(typ, d.clone());
                d
            }
        };
        // room may span several trips (TRIPS): route() enforces capacity along the route.
        let mut cands: Vec<usize> = (0..self.routes.len())
            .filter(|&b| self.room[b] > self.routes[b].iter().filter(|s| matches!(s, Stop::P { .. })).count() as i32)
            .collect();
        cands.sort_by(|&a, &b| {
            let da = hget(&to_type, self.pos[a]).unwrap_or(INF);
            let db = hget(&to_type, self.pos[b]).unwrap_or(INF);
            da.partial_cmp(&db).unwrap()
        });
        let mut best: (f64, Option<usize>, Vec<Stop>) = (INF, None, vec![]);
        let mut second: (f64, Option<usize>) = (INF, None);
        for &bid in cands.iter().take(*NEAREST) {
            if *ONE_TRUCK {
                // One truck per trip: skip bots already carrying or routed for another truck.
                let other = (0..MAXTR).any(|t| t != unit.0 as usize && self.held[bid][t] > 0)
                    || self.routes[bid].iter().any(|s| matches!(s, Stop::L { tr } if *tr != unit.0));
                if other {
                    continue;
                }
            }
            let mut mine: (f64, Option<Vec<Stop>>) = (INF, None);
            for new in self.insertions(bid, unit) {
                let away = if self.home[bid] != unit.0 as usize { self.truck_w } else { 0.0 };
                let mut d = self.objective_delta(bid, &new) + away;
                if self.aisle_w > 0.0 {
                    if let Some(Stop::P { cell, .. }) = new.iter().find(|s| matches!(s, Stop::P { tr, typ: ty, .. } if *tr == unit.0 && *ty == unit.1) && !self.routes[bid].contains(s)) {
                        d += self.aisle_pen(bid, *cell);
                    }
                }
                if *IDLE_BONUS > 0.0 && d < INF && self.routes[bid].is_empty() && self.base_load[bid] == 0 {
                    // IDLE_BONUS: prefer bots with nothing to do over detours by busy carriers.
                    d -= *IDLE_BONUS;
                }
                if *CONG_OBJ > 0.0 && d < INF {
                    if let Some(Stop::P { cell, .. }) = new.iter().find(|s| matches!(s, Stop::P { tr, typ: ty, .. } if *tr == unit.0 && *ty == unit.1) && !self.routes[bid].contains(s)) {
                        d += *CONG_OBJ * self.congestion(bid, *cell);
                    }
                }
                if *DEFER < 1e8 && d < INF {
                    // DEFER: don't let an extra pickup delay this bot's deliveries to other trucks
                    // by more than DEFER rounds; the unit waits for a later trip instead.
                    let old_stops = self.routes[bid].clone();
                    let old = self.route(bid, &old_stops);
                    let nw = self.route(bid, &new);
                    for tr in 0..MAXTR {
                        if tr != unit.0 as usize && old.0[tr] >= 0.0 && nw.0[tr] - old.0[tr] > *DEFER {
                            d = INF;
                        }
                    }
                }
                if d < mine.0 {
                    mine = (d, Some(new));
                }
            }
            let Some(route) = mine.1 else { continue };
            if mine.0 < best.0 {
                second = (best.0, best.1);
                best = (mine.0, Some(bid), route);
            } else if mine.0 < second.0 {
                second = (mine.0, Some(bid));
            }
        }
        (best, second)
    }

    fn commit(&mut self, bid: usize, stops: Vec<Stop>) {
        let old_stops = self.routes[bid].clone();
        let old = self.route(bid, &old_stops);
        for tr in 0..self.arrivals.len() {
            if old.0[tr] >= 0.0 {
                self.arrivals[tr][bid] = -1.0;
            }
        }
        let new = self.route(bid, &stops);
        self.routes[bid] = stops;
        for tr in 0..self.arrivals.len() {
            if new.0[tr] >= 0.0 {
                self.arrivals[tr][bid] = new.0[tr];
            }
        }
    }

    fn repair(&mut self, mut units: Vec<(u8, u8)>, deadline: Instant) -> Vec<(u8, u8)> {
        while !units.is_empty() && Instant::now() < deadline {
            let mut pick: Option<(f64, f64, usize, usize, Vec<Stop>)> = None;
            for (k, &u) in units.iter().enumerate() {
                let (best, second) = self.best_insertions(u);
                let Some(bid) = best.1 else { continue };
                if (u.0 as usize) >= self.ph_from && best.0 > self.ph_max {
                    continue; // phantom (guessed) unit: only when cheap
                }
                let regret = if second.1.is_some() { second.0 - best.0 } else { 1e6 };
                let better = match &pick {
                    None => true,
                    Some((r, nb, ..)) => regret > *r || (regret == *r && -best.0 > *nb),
                };
                if better {
                    pick = Some((regret, -best.0, k, bid, best.2));
                }
            }
            let Some((_, neg, k, bid, route)) = pick else { break };
            if -neg == INF {
                break;
            }
            self.commit(bid, route);
            units.remove(k);
        }
        units
    }

    fn total(&mut self) -> f64 {
        let mut j = 0.0;
        for (k, a) in self.arrivals.iter().enumerate() {
            let m = a.iter().cloned().fold(-1.0, f64::max);
            if m >= 0.0 {
                j += m * self.tw[k];
                if *LATE_SQ > 0.0 && k < self.ready.len() {
                    // LATE_SQ: squared lateness past docking (a truck waiting long costs disproportionately).
                    let late = (m - self.ready[k]).max(0.0);
                    j += *LATE_SQ * late * late * self.tw[k];
                }
            }
        }
        let mut s = 0.0;
        for b in 0..self.routes.len() {
            let r = self.routes[b].clone();
            s += self.route(b, &r).1;
        }
        let open_real = self.open.iter().filter(|u| (u.0 as usize) < self.ph_from).count();
        let mut away = 0.0;
        for b in 0..self.routes.len() {
            for st in &self.routes[b] {
                if let Stop::P { tr, typ, .. } = st {
                    if *tr as usize != self.home[b] {
                        away += self.truck_w;
                    }
                    // SWITCH_W: a pick that was not on this bot's route last round costs extra (stops
                    // units bouncing between bots from round to round).
                    if *SWITCH_W > 0.0 && b < self.prev_units.len() && !self.prev_units[b].contains(&(*tr, *typ)) {
                        away += *SWITCH_W;
                    }
                }
            }
        }
        j + *ARRIVAL_W * s + *UNASSIGNED * open_real as f64 + away
    }

    /// Drop pick stop i; also drop that truck's load stop if nothing else needs it.
    fn remove_pick(&mut self, bid: usize, i: usize) {
        let mut stops = self.routes[bid].clone();
        let Stop::P { tr, .. } = stops[i] else { return };
        stops.remove(i);
        let still = self.held[bid][tr as usize] > 0 || stops.iter().any(|s| matches!(s, Stop::P { tr: t, .. } if *t == tr));
        if !still {
            stops.retain(|s| *s != Stop::L { tr });
        }
        self.commit(bid, stops);
    }
}

/// PIBT (Okumura et al., AIJ 2022) adapted to ID-order moves: a bot may enter a cell another bot leaves
/// this round only if that bot has a lower index (it moves first). A higher-index blocker is still pushed
/// out (the pusher waits and enters next round).
struct Pibt<'a> {
    nbrs: &'a [Vec<u16>],
    pos: Vec<u16>,
    occ: Vec<i32>,           // bot standing in each cell now (-1 none; spawn never counts)
    next: Vec<Option<u16>>,  // decided next cell per bot
    resv: Vec<i32>,          // cell -> bot that will stand there next round (-1 none, -2 must stay empty)
    dist: Vec<Rc<Vec<u16>>>, // per bot distance-to-goal map (empty = fixed bot)
    tie: Vec<f64>,           // per bot random tie-break
    spawn: Option<u16>,
}

impl<'a> Pibt<'a> {
    fn d(&self, b: usize, c: u16) -> f64 {
        hget(&self.dist[b], c).unwrap_or(1e4)
    }
    fn free_next(&self, c: u16) -> bool {
        Some(c) == self.spawn || self.resv[c as usize] == -1
    }
    fn set(&mut self, b: usize, c: u16) {
        self.next[b] = Some(c);
        if Some(c) != self.spawn {
            self.resv[c as usize] = b as i32;
        }
    }
    fn unset(&mut self, b: usize) {
        if let Some(c) = self.next[b].take() {
            if Some(c) != self.spawn && self.resv[c as usize] == b as i32 {
                self.resv[c as usize] = -1;
            }
        }
    }
    /// Decide bot i's move; `from` is the cell of the bot pushing i (i may not enter it and may not stay).
    /// Returns false if a pushed bot could not get out of the way.
    fn run(&mut self, i: usize, from: Option<u16>, depth: usize) -> bool {
        let pi = self.pos[i];
        let mut cands: Vec<u16> = self.nbrs[pi as usize].clone();
        if from.is_none() {
            cands.push(pi);
        }
        let tie = self.tie[i];
        let mut keyed: Vec<(f64, u16)> = cands.iter().map(|&c| {
            let jit = ((c as f64) * 0.618 + tie).fract() * 0.01;
            let dc = self.d(i, c);
            (dc + if c == pi { if dc == 0.0 { -0.1 } else { 0.5 } } else { 0.0 } + jit, c)
        }).collect();
        keyed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap());
        for &(_, v) in &keyed {
            if Some(v) == from || !self.free_next(v) {
                continue;
            }
            let j = if Some(v) == self.spawn { -1 } else { self.occ[v as usize] };
            if j < 0 || j as usize == i {
                self.set(i, v);
                return true;
            }
            let j = j as usize;
            if let Some(nj) = self.next[j] {
                // Decided occupant: follow it out only if it moves first (lower index).
                if nj != v && j < i {
                    self.set(i, v);
                    return true;
                }
                continue;
            }
            if self.dist[j].is_empty() || depth > 24 {
                continue; // fixed bot (picking / loading) or chain too long
            }
            if j < i {
                self.set(i, v);
                if self.run(j, Some(pi), depth + 1) {
                    return true;
                }
                self.unset(i);
            } else if from.is_none() {
                // Higher-index blocker: push it out while this bot waits; it enters next round.
                self.set(i, pi);
                let keep = self.resv[v as usize];
                self.resv[v as usize] = -2;
                let ok = self.run(j, Some(pi), depth + 1);
                self.resv[v as usize] = keep;
                if ok {
                    return true;
                }
                self.unset(i);
            }
        }
        if from.is_none() {
            self.set(i, pi);
            return true;
        }
        false
    }
}

fn permutations(v: &[usize]) -> Vec<Vec<usize>> {
    if v.len() <= 1 {
        return vec![v.to_vec()];
    }
    let mut out = Vec::new();
    for i in 0..v.len() {
        let mut rest = v.to_vec();
        let x = rest.remove(i);
        for mut p in permutations(&rest) {
            p.insert(0, x);
            out.push(p);
        }
    }
    out
}

// ---------- lookahead planner (1-3 bots) ----------

#[derive(Clone, Copy, Debug)]
enum SStop {
    P { item: usize, cell: u16 },
    L { tr: usize, cell: u16 },
}

/// Exact lookahead: depth-first search over the next few stops (pick an item type at a
/// shelf-side cell, or load at a truck), scored by points per round, using every truck's
/// known order. The first stop of the best sequence is executed; replanned every round.
struct Solo {
    type_cells: Vec<Vec<u16>>,          // per type: reach cells in first-seen order
    reach_item: HashMap<(u16, u8), usize>, // (cell, type) -> item
}

const DEPTH: u32 = 5;
const CELLS_PER_TYPE: usize = 3;

impl Solo {
    fn new(st: &Store, item_type: &[u8]) -> Solo {
        let mut order: Vec<u16> = Vec::new();
        let mut reach_item = HashMap::new();
        let mut cell_types: HashMap<u16, Vec<u8>> = HashMap::new();
        for (item, cells) in st.access.iter().enumerate() {
            if cells.is_empty() {
                continue;
            }
            let typ = item_type[item];
            for &c in cells {
                if !cell_types.contains_key(&c) {
                    order.push(c);
                }
                let e = cell_types.entry(c).or_default();
                if !e.contains(&typ) {
                    e.push(typ);
                }
                reach_item.insert((c, typ), item);
            }
        }
        let mut type_cells = vec![Vec::new(); NT];
        for &c in &order {
            for &t in &cell_types[&c] {
                type_cells[t as usize].push(c);
            }
        }
        Solo { type_cells, reach_item }
    }

    fn plan(&self, st: &Store, pos: u16, inv: &TC, need: &[(usize, TC)], ready: &[f64]) -> Option<SStop> {
        let mut best = (-1.0f64, None);
        let mut need_v: Vec<TC> = need.iter().map(|x| x.1).collect();
        let trucks: Vec<usize> = need.iter().map(|x| x.0).collect();
        let mut inv = *inv;
        self.rec(st, &trucks, ready, pos, 0.0, &mut inv, &mut need_v, 0.0, DEPTH, None, &mut best);
        best.1
    }

    #[allow(clippy::too_many_arguments)]
    fn rec(&self, st: &Store, trucks: &[usize], ready: &[f64], cur: u16, t: f64, inv: &mut TC, need: &mut Vec<TC>, points: f64,
           depth: u32, first: Option<SStop>, best: &mut (f64, Option<SStop>)) {
        if t > 0.0 && points > 0.0 {
            let rate = points / t;
            if rate > best.0 {
                *best = (rate, first);
            }
        }
        if depth == 0 {
            return;
        }
        // Load stops.
        for k in 0..trucks.len() {
            let tr = trucks[k];
            let mut hit = [0i16; NT];
            let mut n = 0;
            for ty in 0..NT {
                hit[ty] = inv[ty].min(need[k][ty]).max(0);
                n += hit[ty];
            }
            if n == 0 {
                continue;
            }
            let (dd, lc) = st.d_load(cur, tr);
            let Some(lc) = lc else { continue };
            let arrive = f64::max(t + dd, ready[tr]) + 1.0;
            let saved_need = need[k];
            let saved_inv = *inv;
            let mut left = 0;
            for ty in 0..NT {
                need[k][ty] -= hit[ty];
                inv[ty] -= hit[ty];
                left += need[k][ty].max(0);
            }
            let gain = n as f64 + if left == 0 { 5.0 } else { 0.0 };
            self.rec(st, trucks, ready, lc, arrive, inv, need, points + gain, depth - 1,
                     first.or(Some(SStop::L { tr, cell: lc })), best);
            need[k] = saved_need;
            *inv = saved_inv;
        }
        // Pick stops.
        let inv_len: i16 = inv.iter().sum();
        if (inv_len as i32) < CAPACITY {
            let row = &st.dist[cur as usize * st.n..(cur as usize + 1) * st.n];
            for ty in 0..NT {
                let mut w = 0;
                for nd in need.iter() {
                    w = w.max(nd[ty]);
                }
                if w - inv[ty] <= 0 {
                    continue;
                }
                let mut cells: Vec<(u16, u16)> = self.type_cells[ty].iter().map(|&c| (row[c as usize], c)).collect();
                cells.sort_by_key(|x| x.0); // stable: ties keep first-seen order
                for &(dd, c) in cells.iter().take(CELLS_PER_TYPE) {
                    if dd == UNREACH {
                        continue;
                    }
                    inv[ty] += 1;
                    let item = self.reach_item[&(c, ty as u8)];
                    self.rec(st, trucks, ready, c, t + dd as f64 + 1.0, inv, need, points, depth - 1,
                             first.or(Some(SStop::P { item, cell: c })), best);
                    inv[ty] -= 1;
                }
            }
        }
    }
}

/// Best stop sequence for one bot over all trucks' remaining needs (shared planner).
/// Returns (points per round, stops with the counts each load delivers).
struct SeqBest {
    rate: f64,
    path: Vec<(SStop, TC)>,
}

impl Solo {
    fn plan_seq(&self, st: &Store, pos: u16, inv: &TC, need: &[(usize, TC)], ready: &[f64], depth: u32) -> SeqBest {
        let mut best = SeqBest { rate: -1.0, path: vec![] };
        let mut need_v: Vec<TC> = need.iter().map(|x| x.1).collect();
        let trucks: Vec<usize> = need.iter().map(|x| x.0).collect();
        let mut inv = *inv;
        let mut path = Vec::with_capacity(depth as usize);
        self.rec_seq(st, &trucks, ready, pos, 0.0, &mut inv, &mut need_v, 0.0, depth, &mut path, &mut best);
        best
    }

    #[allow(clippy::too_many_arguments)]
    fn rec_seq(&self, st: &Store, trucks: &[usize], ready: &[f64], cur: u16, t: f64, inv: &mut TC, need: &mut Vec<TC>, points: f64,
               depth: u32, path: &mut Vec<(SStop, TC)>, best: &mut SeqBest) {
        if t > 0.0 && points > 0.0 {
            let rate = points / t;
            if rate > best.rate {
                best.rate = rate;
                best.path = path.clone();
            }
        }
        if depth == 0 {
            return;
        }
        for k in 0..trucks.len() {
            let tr = trucks[k];
            let mut hit = [0i16; NT];
            let mut n = 0;
            for ty in 0..NT {
                hit[ty] = inv[ty].min(need[k][ty]).max(0);
                n += hit[ty];
            }
            if n == 0 {
                continue;
            }
            let (dd, lc) = st.d_load(cur, tr);
            let Some(lc) = lc else { continue };
            let arrive = f64::max(t + dd, ready[tr]) + 1.0;
            let saved_need = need[k];
            let saved_inv = *inv;
            let mut left = 0;
            for ty in 0..NT {
                need[k][ty] -= hit[ty];
                inv[ty] -= hit[ty];
                left += need[k][ty].max(0);
            }
            let gain = n as f64 + if left == 0 { *SHARED_BONUS } else { 0.0 };
            path.push((SStop::L { tr, cell: lc }, hit));
            self.rec_seq(st, trucks, ready, lc, arrive, inv, need, points + gain, depth - 1, path, best);
            path.pop();
            need[k] = saved_need;
            *inv = saved_inv;
        }
        let inv_len: i16 = inv.iter().sum();
        if (inv_len as i32) < CAPACITY {
            let row = &st.dist[cur as usize * st.n..(cur as usize + 1) * st.n];
            for ty in 0..NT {
                let mut w = 0;
                for nd in need.iter() {
                    w += nd[ty].max(0);
                }
                if w - inv[ty] <= 0 {
                    continue;
                }
                let mut cells: Vec<(u16, u16)> = self.type_cells[ty].iter().map(|&c| (row[c as usize], c)).collect();
                cells.sort_by_key(|x| x.0);
                for &(dd, c) in cells.iter().take(*SHARED_CELLS) {
                    if dd == UNREACH {
                        continue;
                    }
                    inv[ty] += 1;
                    let item = self.reach_item[&(c, ty as u8)];
                    path.push((SStop::P { item, cell: c }, [0; NT]));
                    self.rec_seq(st, trucks, ready, c, t + dd as f64 + 1.0, inv, need, points, depth - 1, path, best);
                    path.pop();
                    inv[ty] -= 1;
                }
            }
        }
    }
}

/// Receding-horizon beam search for one bot (Easy): time-synchronous over stops (pick a type at
/// a shelf-side cell, or load at a truck), every truck's visible order, truck returns; keeps the
/// best `k` states per round by points + w_inv x useful carried items, `h` rounds ahead.
#[derive(Clone)]
struct BState {
    pos: u16,
    inv: [u8; 3],
    n: usize,
    back: Vec<i32>,
    need: Vec<Option<Vec<i16>>>,
    pts: i32,
    first: Option<SStop>,
    path: Vec<SStop>,
    done: Vec<u8>, // completions per truck inside this plan (index into sampled future orders)
}

impl Solo {
    #[allow(clippy::too_many_arguments)]
    fn beam(&self, st: &Store, pos: u16, inv: &[u8], back: &[i32], need: &[Option<Vec<i16>>], ntypes: usize,
            h: i32, k: usize, w_inv: f64, trip: i32) -> Option<SStop> {
        self.beam_path(st, pos, inv, back, need, ntypes, h, k, w_inv, trip).first().copied()
    }

    #[allow(clippy::too_many_arguments)]
    fn beam_path(&self, st: &Store, pos: u16, inv: &[u8], back: &[i32], need: &[Option<Vec<i16>>], ntypes: usize,
            h: i32, k: usize, w_inv: f64, trip: i32) -> Vec<SStop> {
        self.beam_path_s(st, pos, inv, back, need, ntypes, h, k, w_inv, trip, None).1
    }

    /// Beam with optional sampled future orders per truck (used after an in-plan completion).
    /// Returns (best score, best path).
    #[allow(clippy::too_many_arguments)]
    fn beam_path_s(&self, st: &Store, pos: u16, inv: &[u8], back: &[i32], need: &[Option<Vec<i16>>], ntypes: usize,
            h: i32, k: usize, w_inv: f64, trip: i32, samples: Option<&Vec<Vec<Vec<i16>>>>) -> (f64, Vec<SStop>, Vec<(SStop, f64)>) {
        self.beam_path_t(st, pos, inv, back, need, ntypes, h, k, w_inv, trip, samples, None)
    }

    /// Single-truck beam where truck slot 0 is the store's truck `own` (load cells remapped).
    #[allow(clippy::too_many_arguments)]
    fn beam_path_t1(&self, st: &Store, own: usize, pos: u16, inv: &[u8], back: &[i32], need: &[Option<Vec<i16>>], ntypes: usize,
            h: i32, k: usize, w_inv: f64, trip: i32, samples: Option<&Vec<Vec<Vec<i16>>>>) -> (f64, Vec<SStop>, Vec<(SStop, f64)>) {
        let (sc, path, pf) = self.beam_path_t_lc(st, &st.load_cells[own..own + 1], pos, inv, back, need, ntypes, h, k, w_inv, trip, samples, None);
        let fix = |x: SStop| match x { SStop::L { cell, .. } => SStop::L { tr: own, cell }, o => o };
        (sc, path.into_iter().map(fix).collect(), pf.into_iter().map(|(a, b)| (fix(a), b)).collect())
    }

    #[allow(clippy::too_many_arguments)]
    fn beam_path_t(&self, st: &Store, pos: u16, inv: &[u8], back: &[i32], need: &[Option<Vec<i16>>], ntypes: usize,
            h: i32, k: usize, w_inv: f64, trip: i32, samples: Option<&Vec<Vec<Vec<i16>>>>, trips: Option<&Vec<Vec<i32>>>)
            -> (f64, Vec<SStop>, Vec<(SStop, f64)>) {
        self.beam_path_t_lc(st, &st.load_cells, pos, inv, back, need, ntypes, h, k, w_inv, trip, samples, trips)
    }

    #[allow(clippy::too_many_arguments)]
    fn beam_path_t_lc(&self, st: &Store, lcs: &[Vec<u16>], pos: u16, inv: &[u8], back: &[i32], need: &[Option<Vec<i16>>], ntypes: usize,
            h: i32, k: usize, w_inv: f64, trip: i32, samples: Option<&Vec<Vec<Vec<i16>>>>, trips: Option<&Vec<Vec<i32>>>)
            -> (f64, Vec<SStop>, Vec<(SStop, f64)>) {
        let ntr = back.len();
        let cb = tune_f("BEAM_CB", 0.0);
        let useful = |s: &BState| -> f64 {
            let mut u = 0.0;
            for i in 0..s.n {
                let ty = s.inv[i] as usize;
                if s.need.iter().any(|nd| nd.as_ref().map(|v| v[ty] > 0).unwrap_or(false)) {
                    u += 1.0;
                }
            }
            if cb > 0.0 {
                // BEAM_CB: credit trucks close to completion (the +5 is near).
                for nd in s.need.iter().flatten() {
                    let rem: i16 = nd.iter().map(|&x| x.max(0)).sum();
                    u += cb / (1.0 + rem as f64);
                }
            }
            u
        };
        let key = |s: &BState| -> Vec<i32> {
            let mut v = vec![s.pos as i32, s.inv[0] as i32, s.inv[1] as i32, s.inv[2] as i32];
            for t in 0..s.back.len() {
                v.push(s.back[t]);
                match &s.need[t] {
                    None => v.push(-1),
                    Some(nd) => v.extend(nd.iter().map(|&x| x as i32)),
                }
            }
            v
        };
        let mut inv0 = [255u8; 3];
        let mut sorted: Vec<u8> = inv.to_vec();
        sorted.sort();
        for (i, &x) in sorted.iter().enumerate().take(3) {
            inv0[i] = x;
        }
        let start = BState { pos, inv: inv0, n: sorted.len().min(3), back: back.to_vec(), need: need.to_vec(), pts: 0, first: None, path: vec![], done: vec![0; back.len()] };
        let hu = h.max(1) as usize;
        let mut buckets: Vec<HashMap<Vec<i32>, BState>> = (0..hu + 2).map(|_| HashMap::new()).collect();
        buckets[0].insert(key(&start), start);
        let mut best: (f64, Vec<SStop>) = (f64::NEG_INFINITY, vec![]);
        let mut per_first: Vec<(SStop, f64)> = vec![];
        let same = |a: &SStop, b: &SStop| match (a, b) {
            (SStop::P { item: i1, cell: c1 }, SStop::P { item: i2, cell: c2 }) => i1 == i2 && c1 == c2,
            (SStop::L { tr: t1, cell: c1 }, SStop::L { tr: t2, cell: c2 }) => t1 == t2 && c1 == c2,
            _ => false,
        };
        for t in 0..=hu {
            let mut items: Vec<BState> = std::mem::take(&mut buckets[t]).into_values().collect();
            if items.is_empty() {
                continue;
            }
            items.sort_by(|a, b| {
                let ka = a.pts as f64 + w_inv * useful(a);
                let kb = b.pts as f64 + w_inv * useful(b);
                kb.partial_cmp(&ka).unwrap()
            });
            items.truncate(k);
            for s in items {
                let sc = s.pts as f64 + w_inv * useful(&s);
                if s.first.is_some() && sc > best.0 {
                    best = (sc, s.path.clone());
                }
                if let Some(f) = s.first {
                    match per_first.iter_mut().find(|x| same(&x.0, &f)) {
                        Some(x) => if sc > x.1 { x.1 = sc; },
                        None => per_first.push((f, sc)),
                    }
                }
                let tt = t as i32;
                // Loads.
                for tr in 0..ntr {
                    let Some(nd) = &s.need[tr] else { continue };
                    let mut hit = vec![0i16; ntypes];
                    let mut cnt = [0i16; 64];
                    for i in 0..s.n {
                        cnt[s.inv[i] as usize] += 1;
                    }
                    let mut nhit = 0;
                    for ty in 0..ntypes {
                        hit[ty] = cnt[ty].min(nd[ty]).max(0);
                        nhit += hit[ty];
                    }
                    if nhit == 0 {
                        continue;
                    }
                    for &lc in &lcs[tr] {
                        let d = st.d(s.pos, lc);
                        if d >= INF {
                            continue;
                        }
                        let ta = f64::max(tt as f64 + d, s.back[tr] as f64) as i32;
                        if ta > h {
                            continue;
                        }
                        let mut ns = s.clone();
                        ns.pos = lc;
                        let mut left_n: Vec<i16> = nd.clone();
                        let mut rem: Vec<u8> = vec![];
                        let mut h2 = hit.clone();
                        for i in 0..s.n {
                            let ty = s.inv[i] as usize;
                            if h2[ty] > 0 {
                                h2[ty] -= 1;
                                left_n[ty] -= 1;
                            } else {
                                rem.push(s.inv[i]);
                            }
                        }
                        ns.inv = [255; 3];
                        for (i, &x) in rem.iter().enumerate() {
                            ns.inv[i] = x;
                        }
                        ns.n = rem.len();
                        let mut gain = nhit as i32;
                        if left_n.iter().all(|&x| x <= 0) {
                            gain += 5;
                            ns.need[tr] = samples.and_then(|sm| sm[tr].get(ns.done[tr] as usize).cloned());
                            let tp = trips.and_then(|tv| tv[tr].get(ns.done[tr] as usize).copied()).unwrap_or(trip);
                            ns.done[tr] = ns.done[tr].saturating_add(1);
                            ns.back[tr] = ta + tp;
                        } else {
                            ns.need[tr] = Some(left_n);
                        }
                        ns.pts += gain;
                        if ns.first.is_none() {
                            ns.first = Some(SStop::L { tr, cell: lc });
                        }
                        ns.path.push(SStop::L { tr, cell: lc });
                        let nb = (ta + 1) as usize;
                        if nb < buckets.len() {
                            let kk = key(&ns);
                            buckets[nb].entry(kk).or_insert(ns);
                        }
                    }
                }
                // Picks.
                if s.n < 3 {
                    let mut cnt = [0i16; 64];
                    for i in 0..s.n {
                        cnt[s.inv[i] as usize] += 1;
                    }
                    for ty in 0..ntypes {
                        let want: i16 = s.need.iter().map(|nd| nd.as_ref().map(|v| v[ty].max(0)).unwrap_or(0)).sum::<i16>() - cnt[ty];
                        if want <= 0 {
                            continue;
                        }
                        for &c in &self.type_cells[ty] {
                            let d = st.d(s.pos, c);
                            if d >= INF {
                                continue;
                            }
                            let tp = tt + d as i32;
                            if tp > h {
                                continue;
                            }
                            let mut ns = s.clone();
                            ns.pos = c;
                            let mut v: Vec<u8> = ns.inv[..ns.n].to_vec();
                            v.push(ty as u8);
                            v.sort();
                            ns.inv = [255; 3];
                            for (i, &x) in v.iter().enumerate() {
                                ns.inv[i] = x;
                            }
                            ns.n = v.len();
                            let item = self.reach_item[&(c, ty as u8)];
                            if ns.first.is_none() {
                                ns.first = Some(SStop::P { item, cell: c });
                            }
                            ns.path.push(SStop::P { item, cell: c });
                            let nb = (tp + 1) as usize;
                            if nb < buckets.len() {
                                let kk = key(&ns);
                                buckets[nb].entry(kk).or_insert(ns);
                            }
                        }
                    }
                }
            }
        }
        (best.0, best.1, per_first)
    }
}

/// Joint event-driven beam for small fleets (JBEAM): the bot that is free earliest picks its next
/// stop (pick a wanted type, load at a truck, or wait a round); collisions are ignored in the search
/// and handled by the movement planner. Returns each bot's first stop in the best plan.
#[derive(Clone)]
struct JBot {
    pos: u16,
    free: i32,
    inv: [u8; 3],
    n: usize,
}
#[derive(Clone)]
struct JState {
    bots: Vec<JBot>,
    back: Vec<i32>,
    need: Vec<Option<Vec<i16>>>,
    pts: i32,
    first: Vec<Option<SStop>>,
}

impl Solo {
    #[allow(clippy::too_many_arguments)]
    fn jbeam(&self, st: &Store, bots: Vec<JBot>, back: &[i32], need: &[Option<Vec<i16>>], ntypes: usize, h: i32, k: usize,
             w_inv: f64, lam: f64, trip: i32, deadline: Instant) -> Vec<Option<SStop>> {
        let nb = bots.len();
        let ntr = back.len();
        let score = |s: &JState| -> f64 {
            let mut u = 0.0;
            let mut tmin = i32::MAX;
            let mut tsum = 0;
            for b in &s.bots {
                tmin = tmin.min(b.free);
                tsum += b.free;
                for i in 0..b.n {
                    let ty = b.inv[i] as usize;
                    if s.need.iter().any(|nd| nd.as_ref().map(|v| v[ty] > 0).unwrap_or(false)) {
                        u += 1.0;
                    }
                }
            }
            s.pts as f64 + w_inv * u - lam * (tsum - tmin * s.bots.len() as i32) as f64
        };
        let key = |s: &JState| -> Vec<i32> {
            let mut v = vec![];
            for b in &s.bots {
                v.push(b.pos as i32);
                v.push(b.free);
                v.extend(b.inv.iter().map(|&x| x as i32));
            }
            for t in 0..s.back.len() {
                v.push(s.back[t]);
                match &s.need[t] {
                    None => v.push(-1),
                    Some(nd) => v.extend(nd.iter().map(|&x| x as i32)),
                }
            }
            v.push(s.pts);
            v
        };
        let start = JState { bots, back: back.to_vec(), need: need.to_vec(), pts: 0, first: vec![None; nb] };
        let hu = h.max(1) as usize;
        let mut buckets: Vec<HashMap<Vec<i32>, JState>> = (0..hu + 2).map(|_| HashMap::new()).collect();
        buckets[0].insert(key(&start), start);
        let mut best: (f64, Vec<Option<SStop>>) = (f64::NEG_INFINITY, vec![None; nb]);
        let mut t = 0usize;
        let (mut cur_t, mut done_t) = (usize::MAX, 0usize);
        while t <= hu {
            if buckets[t].is_empty() || Instant::now() >= deadline {
                t += 1;
                if Instant::now() >= deadline {
                    break;
                }
                continue;
            }
            let mut items: Vec<(f64, JState)> = std::mem::take(&mut buckets[t]).into_values().map(|s| (score(&s), s)).collect();
            items.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
            if t != cur_t {
                cur_t = t;
                done_t = 0;
            }
            items.truncate(k.saturating_sub(done_t));
            done_t += items.len();
            if items.is_empty() {
                buckets[t].clear();
            }
            for (sc, s) in items {
                if sc > best.0 && s.first.iter().any(|f| f.is_some()) {
                    best = (sc, s.first.clone());
                }
                let b = (0..nb).min_by_key(|&i| (s.bots[i].free, i)).unwrap();
                let tt = s.bots[b].free;
                let push = |ns: JState, buckets: &mut Vec<HashMap<Vec<i32>, JState>>| {
                    let tn = ns.bots.iter().map(|x| x.free).min().unwrap();
                    if tn >= 0 && (tn as usize) < buckets.len() && tn <= h {
                        let kk = key(&ns);
                        buckets[tn as usize].entry(kk).or_insert(ns);
                    }
                };
                // Wait one round (the plan's first stop stays unset for this bot).
                {
                    let mut ns = s.clone();
                    ns.bots[b].free += 1;
                    push(ns, &mut buckets);
                }
                let pos = s.bots[b].pos;
                let mut cnt = [0i16; 64];
                for i in 0..s.bots[b].n {
                    cnt[s.bots[b].inv[i] as usize] += 1;
                }
                for tr in 0..ntr {
                    let Some(nd) = &s.need[tr] else { continue };
                    let mut hit = [0i16; 64];
                    let mut nhit = 0;
                    for ty in 0..ntypes {
                        hit[ty] = cnt[ty].min(nd[ty]).max(0);
                        nhit += hit[ty];
                    }
                    if nhit == 0 {
                        continue;
                    }
                    for &lc in &st.load_cells[tr] {
                        let d = st.d(pos, lc);
                        if d >= INF {
                            continue;
                        }
                        let ta = f64::max(tt as f64 + d, s.back[tr] as f64) as i32;
                        if ta > h {
                            continue;
                        }
                        let mut ns = s.clone();
                        let mut left_n = nd.clone();
                        let mut rem = vec![];
                        let mut h2 = hit;
                        for i in 0..s.bots[b].n {
                            let ty = s.bots[b].inv[i] as usize;
                            if h2[ty] > 0 {
                                h2[ty] -= 1;
                                left_n[ty] -= 1;
                            } else {
                                rem.push(s.bots[b].inv[i]);
                            }
                        }
                        let bb = &mut ns.bots[b];
                        bb.pos = lc;
                        bb.free = ta + 1;
                        bb.inv = [255; 3];
                        for (i, &x) in rem.iter().enumerate() {
                            bb.inv[i] = x;
                        }
                        bb.n = rem.len();
                        let mut gain = nhit as i32;
                        if left_n.iter().all(|&x| x <= 0) {
                            gain += 5;
                            ns.need[tr] = None;
                            ns.back[tr] = ta + trip;
                        } else {
                            ns.need[tr] = Some(left_n);
                        }
                        ns.pts += gain;
                        if ns.first[b].is_none() {
                            ns.first[b] = Some(SStop::L { tr, cell: lc });
                        }
                        push(ns, &mut buckets);
                    }
                }
                if s.bots[b].n < 3 {
                    let mut carried = [0i16; 64];
                    for x in &s.bots {
                        for i in 0..x.n {
                            carried[x.inv[i] as usize] += 1;
                        }
                    }
                    for ty in 0..ntypes {
                        let want: i16 = s.need.iter().map(|nd| nd.as_ref().map(|v| v[ty].max(0)).unwrap_or(0)).sum::<i16>() - carried[ty];
                        if want <= 0 {
                            continue;
                        }
                        for &c in &self.type_cells[ty] {
                            let d = st.d(pos, c);
                            if d >= INF {
                                continue;
                            }
                            let tp = tt + d as i32;
                            if tp > h {
                                continue;
                            }
                            let mut ns = s.clone();
                            let bb = &mut ns.bots[b];
                            bb.pos = c;
                            bb.free = tp + 1;
                            let mut v: Vec<u8> = bb.inv[..bb.n].to_vec();
                            v.push(ty as u8);
                            v.sort();
                            bb.inv = [255; 3];
                            for (i, &x) in v.iter().enumerate() {
                                bb.inv[i] = x;
                            }
                            bb.n = v.len();
                            if ns.first[b].is_none() {
                                let item = self.reach_item[&(c, ty as u8)];
                                ns.first[b] = Some(SStop::P { item, cell: c });
                            }
                            push(ns, &mut buckets);
                        }
                    }
                }
            }
            if buckets[t].is_empty() {
                t += 1;
            }
        }
        if tune_i("JBEAM_DEBUG", 0) == 1 {
            log(&format!("jbeam end t {} best {:.1} late {}", t, best.0, Instant::now() >= deadline));
        }
        best.1
    }
}

static SHARED: std::sync::LazyLock<usize> = std::sync::LazyLock::new(|| tune_i("SHARED", 0) as usize);
static SHARED_CELLS: std::sync::LazyLock<usize> = std::sync::LazyLock::new(|| tune_i("SHARED_CELLS", 3) as usize);
static SHARED_BONUS: std::sync::LazyLock<f64> = std::sync::LazyLock::new(|| tune_f("SHARED_BONUS", 5.0));
static SHARED_DEPTH: std::sync::LazyLock<u32> = std::sync::LazyLock::new(|| tune_i("SHARED_DEPTH", 5) as u32);

// ---------- multi-round rollout (ROLL) ----------

/// Abstract forward model: bots walk BFS-shortest paths (no collisions), pick in one round,
/// load at a docked truck; a completed truck leaves and returns after a sampled trip with a
/// sampled order. Every `replan` rounds (after the first `first_len` rounds, which follow the
/// candidate routes) the plain regret insertion re-plans from scratch. Returns points scored.
struct RollModel<'a> {
    st: &'a Store,
    trips: Vec<i32>,
    sizes: Vec<usize>,
    types: Vec<u8>,
}

#[derive(Clone)]
struct RTruck {
    back: i32, // 0 = docked
    need: TC,
}

impl<'a> RollModel<'a> {
    fn plan(&self, pos: &[u16], inv: &[Vec<(u8, i8)>], trucks: &[RTruck]) -> Vec<Vec<Stop>> {
        let nb = pos.len();
        let ntr = trucks.len();
        let ready: Vec<f64> = trucks.iter().map(|t| t.back as f64).collect();
        let mut held = vec![[0i32; MAXTR]; nb];
        let mut rem: Vec<TC> = trucks.iter().map(|t| t.need).collect();
        for b in 0..nb {
            for &(ty, tr) in &inv[b] {
                if tr >= 0 {
                    held[b][tr as usize] += 1;
                    rem[tr as usize][ty as usize] -= 1;
                }
            }
        }
        let mut ra = Regret {
            st: self.st,
            ready: &ready,
            cache: HashMap::new(),
            pos: pos.to_vec(),
            held: held.clone(),
            base_load: inv.iter().map(|l| l.len() as i32).collect(),
            room: inv.iter().map(|l| CAPACITY - l.len() as i32).collect(),
            type_dist: HashMap::new(),
            routes: vec![vec![]; nb],
            arrivals: vec![vec![-1.0; nb]; ntr],
            open: vec![],
            home: vec![0; nb],
            load_w: 0.0,
            truck_w: 0.0,
            travel: 1.0,
            ready_pad: 0.0,
            urgent: vec![None; nb],
            lc_map: (0..ntr).collect(),
            tw: vec![1.0; ntr],
            ph_from: ntr,
            ph_max: 0.0,
            aisle_home: vec![],
            aisle_w: 0.0,
            qarr: vec![],
            prev_units: vec![],
        };
        for b in 0..nb {
            let s0 = ra.initial(b);
            ra.commit(b, s0);
        }
        let mut units = vec![];
        for tr in 0..ntr {
            for ty in 0..NT {
                for _ in 0..rem[tr][ty].max(0) {
                    units.push((tr as u8, ty as u8));
                }
            }
        }
        let far = Instant::now() + std::time::Duration::from_secs(5);
        ra.repair(units, far);
        ra.routes
    }

    fn step_toward(&self, from: u16, to: u16) -> u16 {
        let d0 = self.st.d(from, to);
        for &n in &self.st.nbrs[from as usize] {
            if self.st.d(n, to) < d0 {
                return n;
            }
        }
        from
    }

    #[allow(clippy::too_many_arguments)]
    fn run(&self, pos0: &[u16], inv0: &[Vec<(u8, i8)>], trucks0: &[RTruck], first: &[Vec<Stop>], first_len: i32,
           replan: i32, h: i32, rng: &mut Rng, term: f64) -> f64 {
        let st = self.st;
        let mut pos = pos0.to_vec();
        let mut inv = inv0.to_vec();
        let mut trucks = trucks0.to_vec();
        let mut routes = first.to_vec();
        let nb = pos.len();
        let mut pts = 0.0;
        let mut since = 0;
        for t in 0..h {
            if t >= first_len && (t == first_len || since >= replan) {
                routes = self.plan(&pos, &inv, &trucks);
                since = 0;
            }
            since += 1;
            let mut closed = vec![false; trucks.len()];
            for b in 0..nb {
                let Some(s) = routes[b].first().copied() else { continue };
                match s {
                    Stop::P { typ, tr, cell, .. } => {
                        if pos[b] == cell {
                            if inv[b].len() < CAPACITY as usize {
                                inv[b].push((typ, tr as i8));
                            }
                            routes[b].remove(0);
                        } else {
                            pos[b] = self.step_toward(pos[b], cell);
                        }
                    }
                    Stop::L { tr } => {
                        let tr = tr as usize;
                        if st.load_cells[tr].contains(&pos[b]) {
                            if trucks[tr].back == 0 && !closed[tr] {
                                let mut keep = vec![];
                                for &(ty, ctr) in &inv[b] {
                                    if ctr as usize == tr && ctr >= 0 && trucks[tr].need[ty as usize] > 0 {
                                        trucks[tr].need[ty as usize] -= 1;
                                        pts += 1.0;
                                    } else {
                                        keep.push((ty, ctr));
                                    }
                                }
                                inv[b] = keep;
                                routes[b].remove(0);
                                if trucks[tr].need.iter().all(|&v| v <= 0) {
                                    pts += 5.0;
                                    closed[tr] = true;
                                    // Leave; the next order is drawn now, ready after the trip.
                                    let trip = if self.trips.is_empty() { 12 } else { self.trips[rng.randrange(self.trips.len())] };
                                    let n = if self.sizes.is_empty() { 4 } else { self.sizes[rng.randrange(self.sizes.len())] };
                                    let mut need = [0i16; NT];
                                    for _ in 0..n {
                                        need[self.types[rng.randrange(self.types.len())] as usize] += 1;
                                    }
                                    trucks[tr] = RTruck { back: trip + 2, need };
                                    // Items committed to this truck by other bots are now loose.
                                    for bb in 0..nb {
                                        for it in inv[bb].iter_mut() {
                                            if it.1 as usize == tr {
                                                it.1 = -1;
                                            }
                                        }
                                    }
                                }
                            }
                            // else: wait for the truck
                        } else {
                            let (_, lc) = st.d_load(pos[b], tr);
                            if let Some(lc) = lc {
                                pos[b] = self.step_toward(pos[b], lc);
                            }
                        }
                    }
                }
            }
            for (k, tk) in trucks.iter_mut().enumerate() {
                if !closed[k] && tk.back > 0 {
                    tk.back -= 1;
                }
            }
        }
        // Terminal credit for items already carried toward a truck.
        let carried: usize = inv.iter().map(|l| l.iter().filter(|x| x.1 >= 0).count()).sum();
        pts + term * carried as f64
    }
}

// ---------- brain ----------

#[derive(Clone)]
enum Action {
    Wait,
    Move(&'static str),
    Pick(usize),
    Load,
}

#[derive(Clone)]
enum Intent {
    Act(Action),
    Go { goals: Vec<u16>, hold: i64, rank: i32 },
}

#[derive(Clone, Copy)]
struct HE {
    f: f64,
    g: f64,
    t: i32,
    cx: i32,
    cy: i32,
    c: u16,
}
impl PartialEq for HE {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}
impl Eq for HE {}
impl PartialOrd for HE {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}
impl Ord for HE {
    // Reversed: BinaryHeap is a max-heap, we want the smallest (f, g, t, x, y).
    fn cmp(&self, o: &Self) -> Ordering {
        o.f.total_cmp(&self.f)
            .then(o.g.total_cmp(&self.g))
            .then(o.t.cmp(&self.t))
            .then(o.cx.cmp(&self.cx))
            .then(o.cy.cmp(&self.cy))
    }
}

struct Brain {
    cfg: Cfg,
    store: Option<Store>,
    item_type: Vec<u8>,
    plans: Vec<Vec<(usize, u8, usize)>>, // bot -> [(item, type, truck)]
    held_pref: Vec<Vec<((u8, usize), i32)>>,
    trip_obs: Vec<i32>,
    cur_paths: Vec<Vec<u16>>,  // paths of the latest plan_moves call
    flow_paths: Vec<Vec<u16>>, // paths of the executed plan (input to TRAFFIC next round)
    dist_plain: Vec<u16>,      // PLAN_PURE: distance table without TRAFFIC costs (for task assignment)
    last_prio: Vec<usize>,     // STICKY: last round's chosen priority order
    tours: Vec<(i32, Vec<u8>)>, // TOURS: per bot (truck or -1, types still to pick)
    tour_inv: Vec<TC>,         // TOURS: last round's inventory counts
    tour_dock: Vec<i32>,
    pibt_age: Vec<f64>,        // PIBT: rounds since each bot last stood at its goal
    last_seg: Vec<i16>,
    ph_hold: Vec<Vec<(u8, usize, u32)>>, // guessed (phantom) items carried: (type, truck, truck generation)
    solo_done: Vec<u32>,
    solo_prev: Vec<String>,
    dodge: Vec<Option<(u16, i64)>>,
    dup: Vec<Option<(usize, u8)>>,
    team: Vec<Option<usize>>,
    tasks: Vec<Vec<u8>>,
    roll_switch: usize,
    size_obs: Vec<usize>,
    last_order_len: Vec<usize>,
    last_tstate: Vec<String>,
    stuck: Vec<i32>,
    starve: Vec<i32>,
    last_seen: Vec<Option<TC>>,
    history: Vec<VecDeque<u16>>,
    prev_pos: Vec<Option<u16>>,
    routes: Vec<Vec<Stop>>,
    rng: Rng,
    solo: Option<Solo>,
    game_t0: Instant,
    last_t: Option<Instant>, // start of the previous round
    last_big: bool,
    big_round_s: f64, // smoothed wall seconds per round (server time included) at the big budget
    // A* scratch (generation-stamped)
    stamp: Vec<u32>,
    epoch: u32,
    gbest: Vec<f64>,
    parent: Vec<i32>,
    plan_cost: f64,
}

struct Parsed {
    ids: Vec<i64>,   // bot ids, sorted
    pos: Vec<u16>,
    inv: Vec<TC>,
    inv_list: Vec<Vec<u8>>,
    tstate: Vec<String>,
    need: Vec<Option<TC>>,
    ready: Vec<f64>,
    rub: Vec<i64>,       // raw rounds_until_back per truck
    req_len: Vec<usize>, // items_required length per truck (0 = none)
    round: i64,
    max_rounds: i64,
}

impl Brain {
    fn new() -> Brain {
        Brain {
            cfg: Cfg::new(1),
            store: None,
            item_type: vec![],
            plans: vec![],
            held_pref: vec![],
            trip_obs: vec![],
            cur_paths: vec![],
            flow_paths: vec![],
            dist_plain: vec![],
            last_prio: vec![],
            tours: vec![],
            tour_inv: vec![],
            tour_dock: vec![],
            pibt_age: vec![],
            last_seg: vec![],
            ph_hold: vec![],
            solo_done: vec![],
            solo_prev: vec![],
            dodge: vec![],
            dup: vec![],
            team: vec![],
            tasks: vec![],
            roll_switch: 0,
            size_obs: vec![],
            last_order_len: vec![],
            last_tstate: vec![],
            stuck: vec![],
            starve: vec![],
            last_seen: vec![],
            history: vec![],
            prev_pos: vec![],
            routes: vec![],
            rng: Rng(0x9E3779B97F4A7C15 ^ 7),
            solo: None,
            game_t0: Instant::now(),
            last_t: None,
            last_big: false,
            big_round_s: 0.0,
            stamp: vec![],
            epoch: 0,
            gbest: vec![],
            parent: vec![],
            plan_cost: 0.0,
        }
    }

    fn reset(&mut self, state: &Value) {
        let nb = state["bots"].as_array().unwrap().len();
        self.cfg = Cfg::new(nb);
        let st = Store::new(state, &self.cfg);
        self.item_type = state["items"].as_array().unwrap().iter().map(|i| st.type_ix[i["type"].as_str().unwrap()]).collect();
        self.plans = vec![vec![]; nb];
        self.held_pref = vec![vec![]; nb];
        self.trip_obs = vec![];
        self.cur_paths = vec![];
        self.flow_paths = vec![];
        self.last_prio = vec![];
        self.tours = vec![];
        self.tour_inv = vec![];
        self.last_seg = vec![-1; nb];
        self.ph_hold = vec![vec![]; nb];
        self.solo_done = vec![];
        self.solo_prev = vec![];
        self.dodge = vec![None; nb];
        self.dup = vec![None; nb];
        self.team = vec![None; nb];
        self.tasks = vec![vec![]; nb];
        self.size_obs = vec![];
        self.last_order_len = vec![];
        self.last_tstate = vec![];
        self.stuck = vec![0; nb];
        self.starve = vec![0; nb];
        self.last_seen = vec![None; nb];
        self.history = vec![VecDeque::new(); nb];
        self.prev_pos = vec![None; nb];
        self.routes = vec![vec![]; nb];
        self.solo = None;
        let sz = (self.cfg.horizon as usize + 3) * st.n;
        self.stamp = vec![0; sz];
        self.gbest = vec![INF; sz];
        self.parent = vec![-1; sz];
        self.epoch = 0;
        self.store = Some(st);
    }

    fn parse(&mut self, state: &Value) -> Parsed {
        let st = self.store.as_mut().unwrap();
        let w = st.w;
        let mut bots: Vec<&Value> = state["bots"].as_array().unwrap().iter().collect();
        bots.sort_by_key(|b| b["id"].as_i64().unwrap());
        let mut p = Parsed {
            ids: vec![], pos: vec![], inv: vec![], inv_list: vec![], tstate: vec![], need: vec![], ready: vec![], rub: vec![], req_len: vec![],
            round: state["round"].as_i64().unwrap_or(0),
            max_rounds: state["max_rounds"].as_i64().unwrap_or(300),
        };
        for b in bots {
            p.ids.push(b["id"].as_i64().unwrap());
            let (x, y) = pt(&b["position"]);
            p.pos.push((y * w + x) as u16);
            let mut c = [0i16; NT];
            let mut l = vec![];
            for t in b["inventory"].as_array().unwrap() {
                let k = st.type_of(t.as_str().unwrap());
                c[k as usize] += 1;
                l.push(k);
            }
            p.inv.push(c);
            p.inv_list.push(l);
        }
        let nt = st.load_cells.len();
        p.tstate = vec![String::new(); nt];
        p.need = vec![None; nt];
        p.ready = vec![0.0; nt];
        p.rub = vec![0; nt];
        p.req_len = vec![0; nt];
        for t in state["trucks"].as_array().unwrap() {
            let Some(&k) = st.truck_ix.get(&t["id"].as_i64().unwrap()) else { continue };
            let s = t["state"].as_str().unwrap_or("").to_string();
            let order = &t["order"];
            p.rub[k] = t["rounds_until_back"].as_i64().unwrap_or(0);
            if order.is_object() {
                p.req_len[k] = order["items_required"].as_array().map(|a| a.len()).unwrap_or(0);
            }
            let usable = s != "leaving" && order.is_object() && !order["complete"].as_bool().unwrap_or(false);
            if usable {
                let mut c = [0i16; NT];
                for x in order["items_required"].as_array().unwrap() {
                    c[st.type_of(x.as_str().unwrap()) as usize] += 1;
                }
                let mut d = [0i16; NT];
                for x in order["items_delivered"].as_array().unwrap() {
                    d[st.type_of(x.as_str().unwrap()) as usize] += 1;
                }
                let mut any = false;
                for ty in 0..NT {
                    c[ty] = (c[ty] - d[ty]).max(0);
                    any |= c[ty] > 0;
                }
                if any {
                    p.need[k] = Some(c);
                    p.ready[k] = if s == "docked" { 0.0 } else { t["rounds_until_back"].as_i64().unwrap_or(0) as f64 };
                }
            }
            p.tstate[k] = s;
        }
        p
    }

    fn move_to(&self, from: u16, to: u16) -> Action {
        let st = self.store.as_ref().unwrap();
        let (x, y) = st.xy(from);
        let (nx, ny) = st.xy(to);
        for (dx, dy, name) in MOVES {
            if nx - x == dx && ny - y == dy {
                return Action::Move(name);
            }
        }
        Action::Wait
    }

    /// Space-time A* to any goal cell where the bot can stay `hold` steps.
    /// `unplanned`: cells of bots not yet planned; they block step 1 and are discouraged after.
    #[allow(clippy::too_many_arguments)]
    fn astar(&mut self, me: i32, start: u16, goals: &[u16], goal_mask: &[bool], hold: i64, res: &Res, unplanned: &[bool],
             back: Option<u16>) -> Option<Vec<u16>> {
        let st = self.store.as_ref().unwrap();
        let horizon = self.cfg.horizon;
        let hmap = st.dist_to_set(goals);
        let h0 = hget(&hmap, start)?;
        let n = st.n;
        self.epoch = self.epoch.wrapping_add(1);
        if self.epoch == 0 {
            self.stamp.iter_mut().for_each(|x| *x = 0);
            self.epoch = 1;
        }
        let epoch = self.epoch;
        let key = |c: u16, t: i32| t as usize * n + c as usize;
        let can_hold = |c: u16, t: i32| -> bool {
            let hi = std::cmp::min(t as i64 + hold, horizon as i64 + 2);
            ((t as i64 + 1)..=hi).all(|k| res.can_be(me, c, k as usize))
        };
        let k0 = key(start, 0);
        self.stamp[k0] = epoch;
        self.gbest[k0] = 0.0;
        self.parent[k0] = -1;
        let mut heap = BinaryHeap::new();
        let (sx, sy) = st.xy(start);
        heap.push(HE { f: h0, g: 0.0, t: 0, cx: sx, cy: sy, c: start });
        let mut best_partial = k0;
        let mut best_score = (0i32, h0);
        let mut expansions = 0usize;
        let mut found: Option<usize> = None;
        let mut hz_best: (f64, usize) = (f64::INFINITY, k0);
        while let Some(HE { f, g, t, c, .. }) = heap.pop() {
            let kc = key(c, t);
            if self.stamp[kc] == epoch && g > self.gbest[kc] {
                continue;
            }
            expansions += 1;
            if goal_mask[c as usize] && can_hold(c, t) {
                // HZ_FIX: a goal reached inside the horizon only at a much higher cost than the estimated
                // total of a path running past the horizon (e.g. 7 wrong-way bay-row steps vs a detour
                // longer than the horizon) loses to that partial path.
                if self.cfg.hz_fix > 0.0 && hz_best.0 + self.cfg.hz_fix < g {
                    found = Some(hz_best.1);
                } else {
                    found = Some(kc);
                }
                break;
            }
            if (-t, f) < best_score {
                best_partial = kc;
                best_score = (-t, f);
            }
            if t >= horizon && f < hz_best.0 {
                hz_best = (f, kc); // HZ_FIX: best path that runs out of horizon (estimated total cost f)
            }
            if t >= horizon || expansions > self.cfg.max_exp {
                continue;
            }
            let nt = t + 1;
            let nb = &st.nbrs[c as usize];
            for idx in 0..=nb.len() {
                let nc = if idx < nb.len() { nb[idx] } else { c };
                let Some(hn) = hget(&hmap, nc) else { continue };
                if !res.can_be(me, nc, nt as usize) {
                    continue;
                }
                // Waiting now costs a little more than waiting later.
                let mut cost = if nc == c { 1.0 + 0.02 * (horizon - t) as f64 } else { st.step_w(c, nc) as f64 };
                if nc != c && !st.visits.is_empty() {
                    // TRAFFIC_AF: spread paths away from cells others plan to use (Han & Yu 2022).
                    cost += *TRAFFIC_AF * st.visits[nc as usize] as f64;
                }
                if *EMPTY_ROW > 0.0 && nc != c && st.load_row[nc as usize] && st.load_row[c as usize] && !goal_mask[nc as usize]
                    && ASTAR_EMPTY.with(|e| e.get()) {
                    cost += *EMPTY_ROW; // EMPTY_ROW: empty bots leave the bay row instead of riding along it
                }
                if st.load_row[nc as usize] && !goal_mask[nc as usize] {
                    cost += self.cfg.row_tax; // keep through-traffic off the bay row
                    // ONEWAY: the bay row is eastbound; a westward step costs extra (except onto a goal).
                    if *ONEWAY > 0.0 && st.load_row[c as usize] && nc + 1 == c {
                        cost += *ONEWAY;
                    }
                }
                if nc != c {
                    if !res.can_arrive(me, nc, nt as usize) {
                        continue;
                    }
                    if unplanned[nc as usize] && !*NORES && !ASTAR_FREE.with(|f| f.get()) && !(!res.row1.is_empty() && res.row1[nc as usize]) {
                        if nt == 1 {
                            continue;
                        }
                        // UNPL_FIX: keep the step's own cost (row direction, traffic) and add the extra.
                        cost = if *UNPL_FIX { cost + *UNPL_C - 1.0 } else { *UNPL_C };
                    }
                    if nt == 1 && Some(nc) == back {
                        cost += *BACK_PEN; // discourage undoing last round's move
                    }
                }
                let ng = g + cost;
                let kn = key(nc, nt);
                if self.stamp[kn] != epoch || ng < self.gbest[kn] {
                    self.stamp[kn] = epoch;
                    self.gbest[kn] = ng;
                    self.parent[kn] = kc as i32;
                    let (x, y) = st.xy(nc);
                    heap.push(HE { f: ng + hn, g: ng, t: nt, cx: x, cy: y, c: nc });
                }
            }
        }
        {
            use std::sync::atomic::Ordering::Relaxed;
            if found.is_some() { ASTAR_STATS[0].fetch_add(1, Relaxed); }
            else if expansions > self.cfg.max_exp { ASTAR_STATS[2].fetch_add(1, Relaxed); }
            else { ASTAR_STATS[1].fetch_add(1, Relaxed); }
        }
        let mut k = found.unwrap_or(best_partial) as i32;
        let mut path = Vec::new();
        while k >= 0 {
            path.push((k as usize % n) as u16);
            k = self.parent[k as usize];
        }
        path.reverse();
        Some(path)
    }

    /// Plan movers in priority order. Returns (actions, first bot left in a conflict).
    fn plan_moves(&mut self, p: &Parsed, intents: &[Intent], order: &[usize], t0: Instant) -> (Vec<Action>, Option<usize>) {
        let (n, spawn, horizon) = {
            let st = self.store.as_ref().unwrap();
            (st.n, st.spawn, self.cfg.horizon)
        };
        let nb = p.pos.len();
        let mut res = Res::new(spawn, n, horizon);
        if *NORES_ROW {
            res.row1 = self.store.as_ref().unwrap().load_row.clone();
        }
        if let Ok(z) = std::env::var("GB_NORES_ZONE") {
            // test only: no reservations in the named zones (row1, cross, bottom, aisles), as SIM_NOCOLL_ZONE.
            let st = self.store.as_ref().unwrap();
            res.row1 = (0..st.n).map(|c| {
                let y = c as i32 / st.w;
                let k = if y == 1 { "row1" } else if y == 9 { "cross" } else if y >= 15 { "bottom" } else { "aisles" };
                let isload = st.load_cells.iter().any(|l| l.contains(&(c as u16)));
                z.split(',').any(|q| q == k || (y == 1 && ((q == "row1load" && isload) || (q == "row1other" && !isload))))
            }).collect();
        }
        for b in 0..nb {
            res.occ[p.pos[b] as usize] = b as i32;
        }
        // ROWBOOK: row-slot booking. Last round's chosen paths book their future bay-row cells (1) or all
        // their future cells (2) for the same bot, first come first served: other bots plan around them
        // whatever their priority this round. A bot that did not follow its plan loses its bookings.
        let rb = *ROWBOOK;
        if rb > 0 && self.flow_paths.len() == nb {
            let st = self.store.as_ref().unwrap();
            for b in 0..nb {
                let fp = &self.flow_paths[b];
                if fp.len() < 3 || fp[1] != p.pos[b] {
                    continue;
                }
                for t in 2..fp.len() {
                    let c = fp[t];
                    if rb == 1 && !st.load_row[c as usize] {
                        continue;
                    }
                    let rel = t - 1;
                    if rel < res.tmax {
                        let k = rel * n + c as usize;
                        if res.occ[k] < 0 {
                            res.occ[k] = b as i32;
                        }
                    }
                }
            }
        }
        let mut acts = vec![Action::Wait; nb];
        for b in 0..nb {
            if let Intent::Act(a) = &intents[b] {
                acts[b] = a.clone();
                res.add(b as i32, &[p.pos[b]], 1, horizon);
            }
        }
        let mut unplanned_cnt = vec![0u8; n];
        for &b in order {
            unplanned_cnt[p.pos[b] as usize] += 1;
        }
        let mut failed = None;
        self.plan_cost = 0.0;
        self.cur_paths = vec![vec![]; nb];
        let mut goal_mask = vec![false; n];
        for &b in order {
            let pb = p.pos[b];
            unplanned_cnt[pb as usize] -= 1;
            let Intent::Go { goals, hold, rank } = &intents[b] else { continue };
            let mut others: Vec<bool> = unplanned_cnt.iter().map(|&k| k > 0).collect();
            if let Some(s) = spawn {
                others[s as usize] = false;
            }
            for &g in goals {
                goal_mask[g as usize] = true;
            }
            let mut path = None;
            if t0.elapsed().as_secs_f64() < self.cfg.round_budget {
                ASTAR_EMPTY.with(|e| e.set(p.inv_list[b].is_empty()));
                // NORES_URGENT (test only, with SIM_NOCOLL_URGENT): a bot holding an item a docked truck still
                // needs plans without reservations.
                ASTAR_FREE.with(|f| f.set(*NORES_URGENT && p.inv_list[b].iter().any(|&ty| (0..p.need.len()).any(|t| p.ready[t] <= 0.0 && p.need[t].map(|n| n[ty as usize] > 0).unwrap_or(false)))));
                path = self.astar(b as i32, pb, goals, &goal_mask, *hold, &res, &others, self.prev_pos[b]);
            }
            for &g in goals {
                goal_mask[g as usize] = false;
            }
            let weight = rank_w(*rank);
            let hmap = self.store.as_ref().unwrap().dist_to_set(goals);
            let hd = |c: u16| hget(&hmap, c).unwrap_or(50.0);
            match path {
                Some(path) if path.len() >= 2 => {
                    let end = *path.last().unwrap();
                    let used = if goals.binary_search(&end).is_ok() { (path.len() - 1) as f64 } else { horizon as f64 };
                    self.plan_cost += weight * (used + hd(end));
                    res.add(b as i32, &path, *hold, horizon);
                    acts[b] = self.move_to(path[0], path[1]);
                    self.cur_paths[b] = path.clone();
                }
                _ => {
                    if failed.is_none() && !(res.can_be(b as i32, pb, 1) && res.can_be(b as i32, pb, 2)) {
                        failed = Some(b); // standing still breaks someone else's plan
                    }
                    res.add(b as i32, &[pb], horizon as i64 + 2, horizon);
                    acts[b] = Action::Wait;
                    self.plan_cost += weight * (horizon as f64 + hd(pb));
                }
            }
        }
        (acts, failed)
    }

    /// Windowed priority-based search (PBS, Ma et al. AAAI 2019; windowed as in RHCR, Li et al. AAAI
    /// 2021). Movers first plan alone; the earliest collision within PBS_W rounds between two movers
    /// is split into "a before b" / "b before a", and the lower one (plus everyone below it) re-plans
    /// around all higher ones. Depth-first; returns the first collision-free node (actions, cost).
    fn pbs_moves(&mut self, p: &Parsed, intents: &[Intent], t0: Instant, deadline_s: f64) -> Option<(Vec<Action>, f64)> {
        let (n, spawn, horizon) = {
            let st = self.store.as_ref().unwrap();
            (st.n, st.spawn, self.cfg.horizon)
        };
        let nb = p.pos.len();
        let w = tune_i("PBS_W", 8) as usize;
        let movers: Vec<usize> = (0..nb).filter(|&b| matches!(intents[b], Intent::Go { .. })).collect();
        let m = movers.len();
        if m == 0 {
            return None;
        }
        let mut acts_fixed = vec![Action::Wait; nb];
        for b in 0..nb {
            if let Intent::Act(a) = &intents[b] {
                acts_fixed[b] = a.clone();
            }
        }
        // Position of a path at time t (stays at its end afterwards).
        let at = |path: &Vec<u16>, t: usize| -> u16 { path[t.min(path.len() - 1)] };
        // Plan mover k given the set of higher movers' paths.
        let plan = |s: &mut Brain, k: usize, higher: &[usize], paths: &Vec<Vec<u16>>| -> (Vec<u16>, f64) {
            let b = movers[k];
            let mut res = Res::new(spawn, n, horizon);
            for o in 0..nb {
                if matches!(intents[o], Intent::Act(_)) {
                    res.add(o as i32, &[p.pos[o]], 1, horizon);
                }
            }
            for &h in higher {
                let hb = movers[h];
                let path = &paths[h];
                let cut = path.len().min(w + 1);
                // A path that ends inside the window stays at its end through the window.
                let hold2 = if path.len() <= w + 1 { (w + 1 - path.len()) as i64 + 1 } else { 0 };
                res.add(hb as i32, &path[..cut], hold2, horizon);
            }
            let Intent::Go { goals, hold, rank } = &intents[b] else { unreachable!() };
            let mut goal_mask = vec![false; n];
            for &g in goals {
                goal_mask[g as usize] = true;
            }
            let others = vec![false; n];
            let pb = p.pos[b];
            let hold_w = (*hold).max(w as i64);
            let path = s.astar(b as i32, pb, goals, &goal_mask, hold_w, &res, &others, s.prev_pos[b]).unwrap_or_else(|| vec![pb]);
            let st = s.store.as_ref().unwrap();
            let hmap = st.dist_to_set(goals);
            let end = *path.last().unwrap();
            let used = if goals.binary_search(&end).is_ok() { (path.len() - 1) as f64 } else { horizon as f64 };
            let cost = rank_w(*rank) * (used + hget(&hmap, end).unwrap_or(50.0));
            (path, cost)
        };
        // Collision between movers i and j within the window (ID order decides who may follow).
        let collide = |paths: &Vec<Vec<u16>>, i: usize, j: usize| -> Option<usize> {
            let (bi, bj) = (movers[i], movers[j]);
            for t in 1..=w {
                let (a0, a1) = (at(&paths[i], t - 1), at(&paths[i], t));
                let (c0, c1) = (at(&paths[j], t - 1), at(&paths[j], t));
                if Some(a1) == spawn && Some(c1) == spawn {
                    continue;
                }
                if a1 == c1 {
                    return Some(t);
                }
                // i enters j's old cell: fine only if j moved earlier in the round (lower id) and left.
                if a1 == c0 && a1 != a0 && !(bj < bi && c1 != c0) {
                    return Some(t);
                }
                if c1 == a0 && c1 != c0 && !(bi < bj && a1 != a0) {
                    return Some(t);
                }
            }
            None
        };
        // Root.
        let mut paths: Vec<Vec<u16>> = vec![vec![]; m];
        let mut costs = vec![0.0; m];
        for k in 0..m {
            let (pa, c) = plan(self, k, &[], &paths);
            paths[k] = pa;
            costs[k] = c;
        }
        // higher[k] = movers with priority over k (transitive closure kept explicitly).
        struct Node { paths: Vec<Vec<u16>>, costs: Vec<f64>, higher: Vec<Vec<bool>> }
        let mut stack = vec![Node { paths, costs, higher: vec![vec![false; m]; m] }];
        let mut nodes = 0usize;
        while let Some(node) = stack.pop() {
            nodes += 1;
            if t0.elapsed().as_secs_f64() > deadline_s || nodes > tune_i("PBS_NODES", 400) as usize {
                if tune_i("PBS_DEBUG", 0) == 1 {
                    log(&format!("pbs FAIL round {} nodes {} t {:.3} stack {} movers {}", p.round, nodes, t0.elapsed().as_secs_f64(), stack.len(), m));
                }
                break;
            }
            // Earliest collision.
            let mut first: Option<(usize, usize, usize)> = None;
            for i in 0..m {
                for j in (i + 1)..m {
                    if let Some(t) = collide(&node.paths, i, j) {
                        if first.map(|f| t < f.0).unwrap_or(true) {
                            first = Some((t, i, j));
                        }
                    }
                }
            }
            let Some((_, i, j)) = first else {
                // Collision-free within the window.
                let mut acts = acts_fixed.clone();
                for k in 0..m {
                    let b = movers[k];
                    let pa = &node.paths[k];
                    acts[b] = if pa.len() >= 2 { self.move_to(pa[0], pa[1]) } else { Action::Wait };
                }
                let total: f64 = node.costs.iter().sum();
                if tune_i("PBS_DEBUG", 0) == 1 {
                    log(&format!("pbs round {} nodes {} cost {:.1}", p.round, nodes, total));
                }
                return Some((acts, total));
            };
            let mut children = vec![];
            for (hi, lo) in [(i, j), (j, i)] {
                if node.higher[hi][lo] {
                    continue; // would create a cycle
                }
                let mut higher = node.higher.clone();
                // lo and everything below lo gain hi and everything above hi.
                let above_hi: Vec<usize> = (0..m).filter(|&x| x == hi || node.higher[hi][x]).collect();
                let below_lo: Vec<usize> = (0..m).filter(|&x| x == lo || node.higher[x][lo]).collect();
                for &x in &below_lo {
                    for &y in &above_hi {
                        higher[x][y] = true;
                    }
                }
                let mut paths = node.paths.clone();
                let mut costs = node.costs.clone();
                // Re-plan lo, then any agent below it that now collides with an agent above it.
                let mut todo: Vec<usize> = below_lo.clone();
                todo.sort_by_key(|&x| higher[x].iter().filter(|&&h| h).count());
                let mut ok = true;
                for &x in &todo {
                    let hs: Vec<usize> = (0..m).filter(|&y| higher[x][y]).collect();
                    let needs = x == lo || hs.iter().any(|&y| collide(&paths, x, y).is_some());
                    if !needs {
                        continue;
                    }
                    if t0.elapsed().as_secs_f64() > deadline_s {
                        ok = false;
                        break;
                    }
                    let (pa, c) = plan(self, x, &hs, &paths);
                    paths[x] = pa;
                    costs[x] = c;
                }
                // Infeasible if lo still collides with an agent above it (it cannot get out of the way).
                if ok && (0..m).any(|y| higher[lo][y] && collide(&paths, lo, y).is_some()) {
                    ok = false;
                }
                if ok {
                    let total: f64 = costs.iter().sum();
                    children.push((total, Node { paths, costs, higher }));
                }
            }
            children.sort_by(|a, b| b.0.partial_cmp(&a.0).unwrap());
            for (_, c) in children {
                stack.push(c);
            }
        }
        if tune_i("PBS_DEBUG", 0) == 1 && t0.elapsed().as_secs_f64() <= deadline_s {
            log(&format!("pbs EMPTY round {} nodes {}", p.round, nodes));
        }
        None
    }

    fn park_goals(&self, pb: u16, central: bool) -> Vec<u16> {
        let st = self.store.as_ref().unwrap();
        let (list, mask) = if central { (&st.central_park, &st.central_mask) } else { (&st.parking, &st.parking_mask) };
        if mask[pb as usize] {
            let mut g = vec![pb];
            g.extend(st.nbrs[pb as usize].iter().copied().filter(|&c| mask[c as usize]));
            g.sort();
            g
        } else {
            list.clone()
        }
    }

    fn solo_step(&mut self, p: &Parsed) -> Vec<Action> {
        if self.solo.is_none() {
            self.solo = Some(Solo::new(self.store.as_ref().unwrap(), &self.item_type));
        }
        let st = self.store.as_ref().unwrap();
        let (pb, inv) = (p.pos[0], p.inv[0]);
        let need: Vec<(usize, TC)> = (0..p.need.len()).filter_map(|t| p.need[t].map(|c| (t, c))).collect();
        if let Some(here) = st.here_truck(pb) {
            if p.tstate[here] == "docked" {
                if let Some(nd) = p.need[here] {
                    if (0..NT).any(|ty| inv[ty] > 0 && nd[ty] > 0) {
                        return vec![Action::Load];
                    }
                }
            }
        }
        let stop = if tune_i("BEAM", 1) == 1 {
            let ntypes = st.items_by_type.len().min(NT).min(64);
            let ntr = p.need.len();
            let back: Vec<i32> = (0..ntr).map(|t| if p.need[t].is_some() { p.ready[t] as i32 } else { p.rub[t] as i32 }).collect();
            let needv: Vec<Option<Vec<i16>>> = (0..ntr).map(|t| p.need[t].map(|c| c[..ntypes].to_vec())).collect();
            let h = tune_i("BEAM_H", 60).min((p.max_rounds - 1 - p.round).max(1)) as i32;
            // Sampled futures by default (3 samples x 80 states, 40 rounds: +2.6 / +4.2 vs one beam);
            // fall back to the single beam if the game is on pace to use more than 95 s of 120 s.
            let used = self.game_t0.elapsed().as_secs_f64();
            let pace = used / (p.round as f64 + 1.0) * p.max_rounds as f64;
            let samples_n = if pace > tune_f("BEAM_PACE", 95.0) { 0 } else { tune_i("BEAM_SAMPLES", 3) as usize };
            if samples_n == 0 {
                self.solo.as_ref().unwrap().beam(st, pb, &p.inv_list[0], &back, &needv, ntypes, h,
                    tune_i("BEAM_K", 300) as usize, tune_f("BEAM_W", 0.9), tune_i("BEAM_TRIP", 11) as i32)
            } else {
                // Sampled futures: each sample draws the orders a truck gets after completing inside
                // the plan (sizes seen so far, uniform types); the first stop most samples choose wins.
                for &l in &p.req_len {
                    if l > 0 && !self.size_obs.contains(&l) {
                        self.size_obs.push(l);
                    }
                }
                let sizes = if self.size_obs.is_empty() { vec![3usize, 4] } else { self.size_obs.clone() };
                let (lo, hi) = (*sizes.iter().min().unwrap(), *sizes.iter().max().unwrap());
                let types: Vec<usize> = (0..ntypes).filter(|&t| !st.items_by_type[t].is_empty()).collect();
                let mut votes: Vec<(SStop, usize, f64)> = vec![];
                let mut sums: Vec<(SStop, f64, usize)> = vec![];
                let mut return_first: Option<SStop> = None;
                let (tlo, thi) = (tune_i("TRIP_LO", 9) as usize, tune_i("TRIP_HI", 13) as usize);
                // STABLE_SAMPLES: each sample's future orders for a truck stay fixed until that truck
                // completes again (seeded by sample, truck and its completion count), so plans do not
                // flicker between rounds.
                if self.solo_done.len() != ntr {
                    self.solo_done = vec![0; ntr];
                    self.solo_prev = vec![String::new(); ntr];
                }
                for t in 0..ntr {
                    if p.tstate[t] == "leaving" && self.solo_prev[t] != "leaving" {
                        self.solo_done[t] += 1;
                    }
                    self.solo_prev[t] = p.tstate[t].clone();
                }
                let stable = tune_i("STABLE_SAMPLES", 0) == 1;
                for si in 0..samples_n {
                    let sm: Vec<Vec<Vec<i16>>> = (0..ntr).map(|t| {
                        let mut r = Rng(0x9E37_79B9_7F4A_7C15 ^ ((si as u64 + 1) * 1_000_003) ^ ((t as u64 + 1) * 7919) ^ ((self.solo_done[t] as u64 + 1) * 104_729));
                        (0..6).map(|_| {
                            let rr = if stable { &mut r } else { &mut self.rng };
                            let n = lo + rr.randrange(hi - lo + 1);
                            let mut v = vec![0i16; ntypes];
                            for _ in 0..n {
                                v[types[rr.randrange(types.len())]] += 1;
                            }
                            v
                        }).collect()
                    }).collect();
                    let tv: Vec<Vec<i32>> = (0..ntr).map(|_| (0..6).map(|_| (tlo + self.rng.randrange(thi - tlo + 1)) as i32).collect()).collect();
                    let mut need_s = needv.clone();
                    let mut back_s = back.clone();
                    if tune_i("FILL_LEAVING", 0) == 1 {
                        // A truck that just left: its next order shows next round; guess it now.
                        for t in 0..ntr {
                            if need_s[t].is_none() && p.tstate[t] == "leaving" {
                                need_s[t] = Some(sm[t][5].clone());
                                back_s[t] = p.rub[t] as i32;
                            }
                        }
                    }
                    let (sc, path, pf) = self.solo.as_ref().unwrap().beam_path_t(st, pb, &p.inv_list[0], &back_s, &need_s, ntypes,
                        h.min(tune_i("BEAM_SH", 40) as i32), tune_i("BEAM_SK", 80) as usize, tune_f("BEAM_W", 0.9), tune_i("BEAM_TRIP", 11) as i32, Some(&sm),
                        if tune_i("TRIP_SAMPLE", 0) == 1 { Some(&tv) } else { None });
                    for (f, v) in pf {
                        let same = |a: &SStop, b: &SStop| match (a, b) {
                            (SStop::P { item: i1, cell: c1 }, SStop::P { item: i2, cell: c2 }) => i1 == i2 && c1 == c2,
                            (SStop::L { tr: t1, cell: c1 }, SStop::L { tr: t2, cell: c2 }) => t1 == t2 && c1 == c2,
                            _ => false,
                        };
                        match sums.iter_mut().find(|x| same(&x.0, &f)) {
                            Some(x) => { x.1 += v; x.2 += 1; }
                            None => sums.push((f, v, 1)),
                        }
                    }
                    if let Some(&f) = path.first() {
                        let same = |a: &SStop, b: &SStop| match (a, b) {
                            (SStop::P { item: i1, cell: c1 }, SStop::P { item: i2, cell: c2 }) => i1 == i2 && c1 == c2,
                            (SStop::L { tr: t1, cell: c1 }, SStop::L { tr: t2, cell: c2 }) => t1 == t2 && c1 == c2,
                            _ => false,
                        };
                        if let Some(v) = votes.iter_mut().find(|v| same(&v.0, &f)) {
                            v.1 += 1;
                            v.2 += sc;
                        } else {
                            votes.push((f, 1, sc));
                        }
                    }
                }
                if tune_i("VOTE_SUM", 0) == 1 {
                    // Expected score per first stop over samples (missing = sample's own best minus 5).
                    sums.retain(|x| x.2 == samples_n);
                    sums.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
                    if let Some(x) = sums.first() {
                        return_first = Some(x.0);
                    }
                }
                votes.sort_by(|a, b| b.1.cmp(&a.1).then(b.2.partial_cmp(&a.2).unwrap()));
                if return_first.is_some() { return_first } else { votes.first().map(|v| v.0) }
            }
        } else {
            self.solo.as_ref().unwrap().plan(st, pb, &inv, &need, &p.ready)
        };
        let goal: Vec<u16> = match stop {
            None => {
                if st.parking_mask[pb as usize] { vec![pb] } else { st.parking.clone() }
            }
            Some(SStop::P { item, cell }) => {
                if pb == cell {
                    return vec![Action::Pick(item)];
                }
                vec![cell]
            }
            Some(SStop::L { tr, cell }) => {
                if st.load_cells[tr].contains(&pb) {
                    return vec![Action::Wait];
                }
                vec![cell]
            }
        };
        let dist = st.dist_to_set(&goal);
        let mut cands = st.nbrs[pb as usize].clone();
        cands.push(pb);
        let nxt = *cands.iter().min_by(|&&a, &&b| {
            let da = hget(&dist, a).unwrap_or(INF);
            let db = hget(&dist, b).unwrap_or(INF);
            da.partial_cmp(&db).unwrap().then((a != pb).cmp(&(b != pb)))
        }).unwrap();
        vec![self.move_to(pb, nxt)]
    }

    /// Small fleets: each bot owns one truck (dedicated) and runs the lookahead for it.
    fn multi_solo(&mut self, p: &Parsed, t0: Instant) -> Vec<Action> {
        if self.solo.is_none() {
            self.solo = Some(Solo::new(self.store.as_ref().unwrap(), &self.item_type));
        }
        let nb = p.pos.len();
        let horizon = self.cfg.horizon as i64;
        let mut left: Vec<Option<TC>> = p.need.clone();
        let mut total_need = [0i16; NT];
        for nd in p.need.iter().flatten() {
            for ty in 0..NT {
                total_need[ty] += nd[ty];
            }
        }
        let mut order: Vec<usize> = (0..nb).collect();
        order.sort_by_key(|&b| -(0..NT).map(|ty| p.inv[b][ty].min(total_need[ty]) as i32).sum::<i32>());
        let mut sorted_ids: Vec<(i64, usize)> = {
            let st = self.store.as_ref().unwrap();
            st.truck_ids.iter().enumerate().map(|(k, &id)| (id, k)).collect()
        };
        sorted_ids.sort();
        let mut intents = vec![Intent::Act(Action::Wait); nb];
        for &b in &order {
            let st = self.store.as_ref().unwrap();
            let pb = p.pos[b];
            let inv = p.inv[b];
            let own = sorted_ids[(p.ids[b] as usize) % sorted_ids.len()].1;
            let left_b: Vec<(usize, TC)> = left[own].map(|c| vec![(own, c)]).unwrap_or_default();
            if let Some(here) = st.here_truck(pb) {
                if p.tstate[here] == "docked" {
                    if let Some(&(_, lb)) = left_b.iter().find(|x| x.0 == here) {
                        if (0..NT).any(|ty| inv[ty] > 0 && lb[ty] > 0) {
                            intents[b] = Intent::Act(Action::Load);
                            if let Some(l) = left[here].as_mut() {
                                for ty in 0..NT {
                                    l[ty] -= inv[ty].min(l[ty]).max(0);
                                }
                            }
                            continue;
                        }
                    }
                }
            }
            let stop = self.solo.as_ref().unwrap().plan(st, pb, &inv, &left_b, &p.ready);
            intents[b] = match stop {
                None => Intent::Go { goals: self.park_goals(pb, false), hold: horizon + 2, rank: 4 },
                Some(SStop::P { item, cell }) => {
                    if pb == cell { Intent::Act(Action::Pick(item)) } else { Intent::Go { goals: vec![cell], hold: 2, rank: 1 } }
                }
                Some(SStop::L { tr, .. }) => {
                    let mut cells = st.load_cells[tr].clone();
                    cells.sort();
                    if cells.contains(&pb) {
                        Intent::Go { goals: vec![pb], hold: horizon + 2, rank: 0 }
                    } else {
                        let r = p.ready[tr];
                        Intent::Go { goals: cells, hold: f64::max(2.0, r + 2.0) as i64, rank: if r == 0.0 { 0 } else { 2 } }
                    }
                }
            };
        }
        let movers: Vec<usize> = (0..nb).filter(|&b| matches!(intents[b], Intent::Go { .. })).collect();
        for &b in &movers {
            if let Intent::Go { rank, .. } = intents[b] {
                self.starve[b] = if rank <= 1 { self.starve[b] + 1 } else { 0 };
            }
        }
        let mut order_ids = movers.clone();
        let key = |b: usize, s: &Brain| -> f64 {
            let Intent::Go { rank, .. } = intents[b] else { return 0.0 };
            rank as f64 - (s.stuck[b].min(12) as f64) / 3.0 - s.starve[b] as f64 / 4.0
        };
        order_ids.sort_by(|&a, &b| key(a, self).partial_cmp(&key(b, self)).unwrap().then(a.cmp(&b)));
        let mut acts = vec![];
        for _ in 0..4 {
            let (a, failed) = self.plan_moves(p, &intents, &order_ids, t0);
            acts = a;
            let Some(f) = failed else { break };
            order_ids.retain(|&x| x != f);
            order_ids.insert(0, f);
        }
        acts
    }

    /// Small fleets, shared demand: each bot runs the lookahead over every truck's remaining
    /// need; bots plan in turn and claim what their whole sequence delivers. All bot orders
    /// are tried (3 bots: 6) and the one with the highest summed points per round wins.
    fn shared_solo(&mut self, p: &Parsed, t0: Instant) -> Vec<Action> {
        if self.solo.is_none() {
            self.solo = Some(Solo::new(self.store.as_ref().unwrap(), &self.item_type));
        }
        let nb = p.pos.len();
        let ntr = p.need.len();
        let horizon = self.cfg.horizon as i64;
        let st = self.store.as_ref().unwrap();
        let solo = self.solo.as_ref().unwrap();
        let mut best_total = f64::NEG_INFINITY;
        let mut best_intents: Vec<Intent> = vec![];
        let orders: Vec<Vec<usize>> = if nb <= 4 && tune_i("SHARED_PERM", 1) == 1 { permutations(&(0..nb).collect::<Vec<_>>()) } else { vec![(0..nb).collect()] };
        // Bots standing at a docked truck with something it needs load first, in ID order.
        let mut left0: Vec<Option<TC>> = p.need.clone();
        let mut loading = vec![false; nb];
        for b in 0..nb {
            let inv = p.inv[b];
            if let Some(here) = st.here_truck(p.pos[b]) {
                if p.tstate[here] == "docked" {
                    if let Some(l) = left0[here].as_mut() {
                        if (0..NT).any(|ty| inv[ty] > 0 && l[ty] > 0) {
                            for ty in 0..NT {
                                l[ty] -= inv[ty].min(l[ty]).max(0);
                            }
                            loading[b] = true;
                        }
                    }
                }
            }
        }
        // SBEAM: reserve every carried item against the earliest-ready truck needing it, so other
        // bots do not plan to fetch the same unit; each bot gets its own reservations back.
        let mut own: Vec<Vec<(usize, u8)>> = vec![vec![]; nb];
        if tune_i("SBEAM", 0) == 1 {
            for b in 0..nb {
                if loading[b] {
                    continue;
                }
                for &ty in &p.inv_list[b] {
                    let cand = (0..ntr).filter(|&t| left0[t].map(|l| l[ty as usize] > 0).unwrap_or(false))
                        .min_by(|&a, &c| p.ready[a].partial_cmp(&p.ready[c]).unwrap());
                    if let Some(t) = cand {
                        left0[t].as_mut().unwrap()[ty as usize] -= 1;
                        own[b].push((t, ty));
                    }
                }
            }
        }
        for ord in orders {
            let mut left: Vec<Option<TC>> = left0.clone();
            let mut intents = vec![Intent::Act(Action::Wait); nb];
            let mut total = 0.0;
            for &b in &ord {
                let pb = p.pos[b];
                let mut inv = p.inv[b];
                if loading[b] {
                    // After loading it keeps whatever the truck did not take; plan with that.
                    intents[b] = Intent::Act(Action::Load);
                    continue;
                }
                let _ = &mut inv;
                for &(t, ty) in &own[b] {
                    if let Some(l) = left[t].as_mut() {
                        l[ty as usize] += 1;
                    }
                }
                let need_b: Vec<(usize, TC)> = (0..ntr).filter_map(|t| left[t].map(|c| (t, c))).collect();
                let sb = if tune_i("SBEAM", 0) == 1 {
                    // Beam over this bot's stops against what earlier bots left; hits by replay.
                    let ntypes = st.items_by_type.len().min(NT).min(64);
                    let back: Vec<i32> = (0..ntr).map(|t| if p.need[t].is_some() { p.ready[t] as i32 } else { p.rub[t] as i32 }).collect();
                    let needv: Vec<Option<Vec<i16>>> = (0..ntr).map(|t| left[t].map(|c| c[..ntypes].to_vec()).filter(|v| v.iter().any(|&x| x > 0))).collect();
                    let h = tune_i("BEAM_H", 40).min((p.max_rounds - 1 - p.round).max(1)) as i32;
                    let stops = solo.beam_path(st, pb, &p.inv_list[b], &back, &needv, ntypes, h,
                        tune_i("BEAM_K", 150) as usize, tune_f("BEAM_W", 0.9), tune_i("BEAM_TRIP", 14) as i32);
                    let mut cur_inv = inv;
                    let mut cur_need: Vec<TC> = (0..ntr).map(|t| left[t].unwrap_or([0; NT])).collect();
                    let mut path = vec![];
                    for stp in stops {
                        match stp {
                            SStop::P { item, .. } => {
                                cur_inv[self.item_type[item] as usize] += 1;
                                path.push((stp, [0i16; NT]));
                            }
                            SStop::L { tr, .. } => {
                                let mut hit = [0i16; NT];
                                for ty in 0..NT {
                                    hit[ty] = cur_inv[ty].min(cur_need[tr][ty]).max(0);
                                    cur_inv[ty] -= hit[ty];
                                    cur_need[tr][ty] -= hit[ty];
                                }
                                path.push((stp, hit));
                                // Claim only the current trip: stop once the bot's hands are empty.
                                if tune_i("SBEAM_TRIP", 1) == 1 && cur_inv.iter().all(|&x| x <= 0) {
                                    break;
                                }
                            }
                        }
                    }
                    SeqBest { rate: 1.0, path }
                } else {
                    solo.plan_seq(st, pb, &inv, &need_b, &p.ready, *SHARED_DEPTH)
                };
                if sb.rate > 0.0 {
                    total += sb.rate;
                }
                // Claim the deliveries of the whole sequence, and picks not yet loaded within it
                // against the earliest-ready truck still needing that type.
                let mut pending = [0i16; NT];
                for (stop, hit) in &sb.path {
                    match *stop {
                        SStop::L { tr, .. } => {
                            if let Some(l) = left[tr].as_mut() {
                                for ty in 0..NT {
                                    l[ty] -= hit[ty];
                                    pending[ty] -= hit[ty];
                                }
                            }
                        }
                        SStop::P { item, .. } => {
                            pending[self.item_type[item] as usize] += 1;
                        }
                    }
                }
                for ty in 0..NT {
                    let mut k = pending[ty];
                    while k > 0 {
                        let cand = (0..ntr).filter(|&t| left[t].map(|l| l[ty] > 0).unwrap_or(false))
                            .min_by(|&a, &c| p.ready[a].partial_cmp(&p.ready[c]).unwrap());
                        let Some(t) = cand else { break };
                        left[t].as_mut().unwrap()[ty] -= 1;
                        k -= 1;
                    }
                }
                intents[b] = match sb.path.first().map(|x| x.0) {
                    None => Intent::Go { goals: self.park_goals(pb, false), hold: horizon + 2, rank: 4 },
                    Some(SStop::P { item, cell }) => {
                        if pb == cell { Intent::Act(Action::Pick(item)) } else { Intent::Go { goals: vec![cell], hold: 2, rank: 1 } }
                    }
                    Some(SStop::L { tr, .. }) => {
                        let mut cells = st.load_cells[tr].clone();
                        cells.sort();
                        if cells.contains(&pb) {
                            Intent::Go { goals: vec![pb], hold: horizon + 2, rank: 0 }
                        } else {
                            let r = p.ready[tr];
                            Intent::Go { goals: cells, hold: f64::max(2.0, r + 2.0) as i64, rank: if r == 0.0 { 0 } else { 2 } }
                        }
                    }
                };
            }
            if total > best_total {
                best_total = total;
                best_intents = intents;
            }
        }
        let intents = best_intents;
        let movers: Vec<usize> = (0..nb).filter(|&b| matches!(intents[b], Intent::Go { .. })).collect();
        for &b in &movers {
            if let Intent::Go { rank, .. } = intents[b] {
                self.starve[b] = if rank <= 1 { self.starve[b] + 1 } else { 0 };
            }
        }
        let mut order_ids = movers.clone();
        let key = |b: usize, s: &Brain| -> f64 {
            let Intent::Go { rank, .. } = intents[b] else { return 0.0 };
            rank as f64 - (s.stuck[b].min(12) as f64) / 3.0 - s.starve[b] as f64 / 4.0
        };
        order_ids.sort_by(|&a, &b| key(a, self).partial_cmp(&key(b, self)).unwrap().then(a.cmp(&b)));
        let mut acts = vec![];
        for _ in 0..4 {
            let (a, failed) = self.plan_moves(p, &intents, &order_ids, t0);
            acts = a;
            let Some(f) = failed else { break };
            order_ids.retain(|&x| x != f);
            order_ids.insert(0, f);
        }
        acts
    }

    /// DBEAM: each bot owns one truck (bot i -> i-th truck by id) and runs the Easy beam with sampled
    /// futures for that truck alone; movement by prioritized planning.
    fn dbeam_step(&mut self, p: &Parsed, t0: Instant) -> Vec<Action> {
        if self.solo.is_none() {
            self.solo = Some(Solo::new(self.store.as_ref().unwrap(), &self.item_type));
        }
        let nb = p.pos.len();
        let ntr = p.need.len();
        let horizon = self.cfg.horizon as i64;
        let st = self.store.as_ref().unwrap();
        let ntypes = st.items_by_type.len().min(NT).min(64);
        let mut sorted_ids: Vec<(i64, usize)> = st.truck_ids.iter().enumerate().map(|(k, &id)| (id, k)).collect();
        sorted_ids.sort();
        for &l in &p.req_len {
            if l > 0 && !self.size_obs.contains(&l) {
                self.size_obs.push(l);
            }
        }
        let sizes = if self.size_obs.is_empty() { vec![3usize, 5] } else { self.size_obs.clone() };
        let (lo, hi) = (*sizes.iter().min().unwrap(), *sizes.iter().max().unwrap());
        let types: Vec<usize> = (0..ntypes).filter(|&t| !st.items_by_type[t].is_empty()).collect();
        let mut intents = vec![Intent::Act(Action::Wait); nb];
        for b in 0..nb {
            let pb = p.pos[b];
            let own = sorted_ids[(p.ids[b] as usize) % sorted_ids.len()].1;
            if let Some(here) = st.here_truck(pb) {
                if here == own && p.tstate[here] == "docked" {
                    if let Some(nd) = p.need[here] {
                        if p.inv_list[b].iter().any(|&ty| nd[ty as usize] > 0) {
                            intents[b] = Intent::Act(Action::Load);
                            continue;
                        }
                    }
                }
            }
            let back: Vec<i32> = vec![if p.need[own].is_some() { p.ready[own] as i32 } else { p.rub[own] as i32 }];
            let needv: Vec<Option<Vec<i16>>> = vec![p.need[own].map(|c| c[..ntypes].to_vec())];
            let h = tune_i("BEAM_SH", 40).min((p.max_rounds - 1 - p.round).max(1)) as i32;
            let samples_n = tune_i("BEAM_SAMPLES", 3) as usize;
            let mut votes: Vec<(SStop, usize, f64)> = vec![];
            for _ in 0..samples_n.max(1) {
                let sm: Vec<Vec<Vec<i16>>> = vec![(0..6).map(|_| {
                    let n = lo + self.rng.randrange(hi - lo + 1);
                    let mut v = vec![0i16; ntypes];
                    for _ in 0..n {
                        v[types[self.rng.randrange(types.len())]] += 1;
                    }
                    v
                }).collect()];
                let st = self.store.as_ref().unwrap();
                // Map the single-truck beam onto the real truck index for load cells.
                let (sc, path, _) = self.solo.as_ref().unwrap().beam_path_t1(st, own, pb, &p.inv_list[b], &back, &needv, ntypes, h,
                    tune_i("BEAM_SK", 80) as usize, tune_f("BEAM_W", 0.9), tune_i("BEAM_TRIP", 14) as i32, if samples_n > 0 { Some(&sm) } else { None });
                if let Some(&f) = path.first() {
                    let same = |a: &SStop, c: &SStop| match (a, c) {
                        (SStop::P { item: i1, cell: c1 }, SStop::P { item: i2, cell: c2 }) => i1 == i2 && c1 == c2,
                        (SStop::L { tr: t1, cell: c1 }, SStop::L { tr: t2, cell: c2 }) => t1 == t2 && c1 == c2,
                        _ => false,
                    };
                    if let Some(v) = votes.iter_mut().find(|v| same(&v.0, &f)) { v.1 += 1; v.2 += sc; } else { votes.push((f, 1, sc)); }
                }
            }
            votes.sort_by(|a, c| c.1.cmp(&a.1).then(c.2.partial_cmp(&a.2).unwrap()));
            let st = self.store.as_ref().unwrap();
            intents[b] = match votes.first().map(|v| v.0) {
                None => Intent::Go { goals: vec![pb], hold: 2, rank: 4 },
                Some(SStop::P { item, cell }) => {
                    if pb == cell { Intent::Act(Action::Pick(item)) } else { Intent::Go { goals: vec![cell], hold: 2, rank: 1 } }
                }
                Some(SStop::L { cell, .. }) => {
                    if st.load_cells[own].contains(&pb) {
                        Intent::Go { goals: vec![pb], hold: horizon + 2, rank: 0 }
                    } else {
                        let r = p.ready[own];
                        Intent::Go { goals: vec![cell], hold: f64::max(2.0, r + 2.0) as i64, rank: if r == 0.0 { 0 } else { 2 } }
                    }
                }
            };
        }
        let movers: Vec<usize> = (0..nb).filter(|&b| matches!(intents[b], Intent::Go { .. })).collect();
        for &b in &movers {
            if let Intent::Go { rank, .. } = intents[b] {
                self.starve[b] = if rank <= 1 { self.starve[b] + 1 } else { 0 };
            }
        }
        let mut order_ids = movers.clone();
        let key = |b: usize, s: &Brain| -> f64 {
            let Intent::Go { rank, .. } = intents[b] else { return 0.0 };
            rank as f64 - (s.stuck[b].min(12) as f64) / 3.0 - s.starve[b] as f64 / 4.0
        };
        order_ids.sort_by(|&a, &b| key(a, self).partial_cmp(&key(b, self)).unwrap().then(a.cmp(&b)));
        let mut acts = vec![];
        for _ in 0..4 {
            let (a, failed) = self.plan_moves(p, &intents, &order_ids, t0);
            acts = a;
            let Some(f) = failed else { break };
            order_ids.retain(|&x| x != f);
            order_ids.insert(0, f);
        }
        acts
    }

    fn jbeam_step(&mut self, p: &Parsed, t0: Instant) -> Vec<Action> {
        if self.solo.is_none() {
            self.solo = Some(Solo::new(self.store.as_ref().unwrap(), &self.item_type));
        }
        let nb = p.pos.len();
        let ntr = p.need.len();
        let horizon = self.cfg.horizon as i64;
        let st = self.store.as_ref().unwrap();
        let ntypes = st.items_by_type.len().min(NT).min(64);
        let mut intents = vec![Intent::Act(Action::Wait); nb];
        // Bots at a docked truck holding something it needs load now.
        let mut needv: Vec<Option<Vec<i16>>> = (0..ntr).map(|t| p.need[t].map(|c| c[..ntypes].to_vec())).collect();
        let mut invs: Vec<Vec<u8>> = p.inv_list.clone();
        for b in 0..nb {
            if let Some(here) = st.here_truck(p.pos[b]) {
                if p.tstate[here] == "docked" {
                    if let Some(nd) = needv[here].as_mut() {
                        if p.inv_list[b].iter().any(|&ty| nd[ty as usize] > 0) {
                            intents[b] = Intent::Act(Action::Load);
                            let mut keep = vec![];
                            for &ty in &p.inv_list[b] {
                                if nd[ty as usize] > 0 { nd[ty as usize] -= 1; } else { keep.push(ty); }
                            }
                            invs[b] = keep;
                        }
                    }
                }
            }
        }
        for nd in needv.iter_mut() {
            if nd.as_ref().map(|v| v.iter().all(|&x| x <= 0)).unwrap_or(false) {
                *nd = None;
            }
        }
        let back: Vec<i32> = (0..ntr).map(|t| if p.need[t].is_some() { p.ready[t] as i32 } else { p.rub[t] as i32 }).collect();
        let jb: Vec<JBot> = (0..nb).map(|b| {
            let mut v = invs[b].clone();
            v.sort();
            let mut inv = [255u8; 3];
            for (i, &x) in v.iter().enumerate().take(3) { inv[i] = x; }
            JBot { pos: p.pos[b], free: if matches!(intents[b], Intent::Act(Action::Load)) { 1 } else { 0 }, inv, n: v.len().min(3) }
        }).collect();
        let h = tune_i("JBEAM_H", 40).min((p.max_rounds - 1 - p.round).max(1)) as i32;
        let deadline = t0 + std::time::Duration::from_secs_f64(tune_f("JBEAM_BUDGET", 0.5));
        let firsts = self.solo.as_ref().unwrap().jbeam(st, jb, &back, &needv, ntypes, h, tune_i("JBEAM_K", 300) as usize,
            tune_f("BEAM_W", 0.9), tune_f("JBEAM_LAM", 0.2), tune_i("BEAM_TRIP", 14) as i32, deadline);
        if tune_i("JBEAM_DEBUG", 0) == 1 {
            log(&format!("jbeam round {} firsts {:?} back {:?} need {:?}", p.round, firsts, back, needv.iter().map(|n| n.as_ref().map(|v| v.iter().sum::<i16>())).collect::<Vec<_>>()));
        }
        for b in 0..nb {
            if matches!(intents[b], Intent::Act(Action::Load)) {
                continue;
            }
            let pb = p.pos[b];
            intents[b] = match firsts[b] {
                // The plan's first step for this bot is to wait: stay (park only if on the bay row).
                None => if st.load_row[pb as usize] && tune_i("JBEAM_PARK", 0) == 1 { Intent::Go { goals: self.park_goals(pb, false), hold: horizon + 2, rank: 4 } } else { Intent::Go { goals: vec![pb], hold: 2, rank: 4 } },
                Some(SStop::P { item, cell }) => {
                    if pb == cell { Intent::Act(Action::Pick(item)) } else { Intent::Go { goals: vec![cell], hold: 2, rank: 1 } }
                }
                Some(SStop::L { tr, cell }) => {
                    if st.load_cells[tr].contains(&pb) {
                        Intent::Go { goals: vec![pb], hold: horizon + 2, rank: 0 }
                    } else {
                        let r = p.ready[tr];
                        Intent::Go { goals: vec![cell], hold: f64::max(2.0, r + 2.0) as i64, rank: if r == 0.0 { 0 } else { 2 } }
                    }
                }
            };
        }
        let movers: Vec<usize> = (0..nb).filter(|&b| matches!(intents[b], Intent::Go { .. })).collect();
        for &b in &movers {
            if let Intent::Go { rank, .. } = intents[b] {
                self.starve[b] = if rank <= 1 { self.starve[b] + 1 } else { 0 };
            }
        }
        let mut order_ids = movers.clone();
        let key = |b: usize, s: &Brain| -> f64 {
            let Intent::Go { rank, .. } = intents[b] else { return 0.0 };
            rank as f64 - (s.stuck[b].min(12) as f64) / 3.0 - s.starve[b] as f64 / 4.0
        };
        order_ids.sort_by(|&a, &b| key(a, self).partial_cmp(&key(b, self)).unwrap().then(a.cmp(&b)));
        let mut acts = vec![];
        for _ in 0..4 {
            let (a, failed) = self.plan_moves(p, &intents, &order_ids, t0);
            acts = a;
            let Some(f) = failed else { break };
            order_ids.retain(|&x| x != f);
            order_ids.insert(0, f);
        }
        acts
    }

    fn decide(&mut self, state: &Value) -> Vec<Value> {
        let t0 = Instant::now();
        let need_reset = match &self.store {
            None => true,
            Some(st) => st.w as i64 != state["grid"]["width"].as_i64().unwrap_or(0),
        };
        if need_reset {
            self.reset(state);
            self.game_t0 = t0;
            self.last_t = None;
            self.big_round_s = 0.0;
        }
        let p = self.parse(state);
        let nb = p.pos.len();
        // Spend more planning time only while the whole game stays well inside its limit.
        let base = Cfg::new(nb);
        // Wall time per round includes the server's own time, which is larger in ranked games
        // than in the simulator. Keep the big budget whenever the projected game time, at the
        // measured big-budget pace, still fits 85% of the limit.
        let used = (t0 - self.game_t0).as_secs_f64();
        if let Some(lt) = self.last_t {
            if self.last_big {
                let dt = (t0 - lt).as_secs_f64();
                self.big_round_s = if self.big_round_s == 0.0 { dt } else { 0.9 * self.big_round_s + 0.1 * dt };
            }
        }
        let rounds_left = ((p.max_rounds - p.round).max(1)) as f64;
        let big = base.big_budget > 1.0 && used + rounds_left * self.big_round_s <= tune_f("TIME_FRAC", 0.85) * base.game_limit;
        self.last_t = Some(t0);
        self.last_big = big;
        let f = if big { base.big_budget } else { 1.0 };
        self.cfg.assign_budget = base.assign_budget * f;
        self.cfg.pp_budget = base.pp_budget * f;
        self.cfg.pp_tries = (base.pp_tries as f64 * f).round() as usize;

        // Stuck: no pickup/load and only revisiting recent cells (covers oscillation).
        for b in 0..nb {
            if self.last_seen[b] != Some(p.inv[b]) {
                self.starve[b] = 0;
            }
            if self.last_seen[b] != Some(p.inv[b]) || !self.history[b].contains(&p.pos[b]) {
                self.stuck[b] = 0;
            } else {
                self.stuck[b] += 1;
            }
            self.prev_pos[b] = self.history[b].back().copied();
            self.history[b].push_back(p.pos[b]);
            if self.history[b].len() > 6 {
                self.history[b].pop_front();
            }
            self.last_seen[b] = Some(p.inv[b]);
        }

        let acts = if nb == 1 {
            self.solo_step(&p)
        } else if tune_i("TEAMS", 0) > 0 && nb >= tune_i("TEAMS", 0) as usize {
            self.teams(&p, t0)
        } else if nb <= tune_i("DBEAM", 0) as usize {
            self.dbeam_step(&p, t0)
        } else if nb <= tune_i("JBEAM", 0) as usize {
            self.jbeam_step(&p, t0)
        } else if nb <= *SHARED {
            self.shared_solo(&p, t0)
        } else if nb <= self.cfg.multi_solo {
            self.multi_solo(&p, t0)
        } else {
            self.fleet(&p, t0)
        };
        let elapsed = t0.elapsed().as_secs_f64();
        if elapsed > 0.3 {
            log(&format!("round {}: slow decision {:.2}s", p.round, elapsed));
        }
        let st = self.store.as_ref().unwrap();
        acts.iter().enumerate().map(|(b, a)| {
            let id = p.ids[b];
            match a {
                Action::Wait => json!({"bot": id, "action": "wait"}),
                Action::Move(m) => json!({"bot": id, "action": m}),
                Action::Pick(i) => json!({"bot": id, "action": "pick_up", "item_id": st.item_ids[*i]}),
                Action::Load => json!({"bot": id, "action": "load"}),
            }
        }).collect()
    }

    /// Order teams (from scratch, for big fleets): every visible order gets its own carriers,
    /// each taking up to 3 of that order's items and nothing else, then waiting by the bay so
    /// the truck loads as soon as it docks.
    fn teams(&mut self, p: &Parsed, t0: Instant) -> Vec<Action> {
        let nb = p.pos.len();
        let ntr = p.need.len();
        let horizon = self.cfg.horizon as i64;
        if self.team.len() != nb {
            self.team = vec![None; nb];
            self.tasks = vec![vec![]; nb];
        }
        let st = self.store.as_ref().unwrap();
        let mut left: Vec<TC> = p.need.iter().map(|n| n.unwrap_or([0; NT])).collect();
        // 1. Carried items and pending tasks against each team's truck.
        let mut held = vec![0i32; nb]; // committed carried items
        for b in 0..nb {
            if let Some(tr) = self.team[b] {
                if p.need[tr].is_none() {
                    self.team[b] = None;
                    self.tasks[b].clear();
                    continue;
                }
                for &ty in &p.inv_list[b] {
                    if left[tr][ty as usize] > 0 {
                        left[tr][ty as usize] -= 1;
                        held[b] += 1;
                    }
                }
            }
        }
        for b in 0..nb {
            if self.team[b].is_none() && !p.inv_list[b].is_empty() {
                // Free bot carrying something: join the earliest truck that wants most of it.
                let mut best: Option<(i32, f64, usize)> = None;
                for tr in 0..ntr {
                    let mut l = left[tr];
                    let mut n = 0;
                    for &ty in &p.inv_list[b] {
                        if l[ty as usize] > 0 {
                            l[ty as usize] -= 1;
                            n += 1;
                        }
                    }
                    if n > 0 && best.map(|x| n > x.0 || (n == x.0 && p.ready[tr] < x.1)).unwrap_or(true) {
                        best = Some((n, p.ready[tr], tr));
                    }
                }
                if let Some((_, _, tr)) = best {
                    self.team[b] = Some(tr);
                    for &ty in &p.inv_list[b] {
                        if left[tr][ty as usize] > 0 {
                            left[tr][ty as usize] -= 1;
                            held[b] += 1;
                        }
                    }
                }
            }
        }
        for b in 0..nb {
            let Some(tr) = self.team[b] else { continue };
            let mut keep = vec![];
            for &ty in &self.tasks[b] {
                if left[tr][ty as usize] > 0 {
                    left[tr][ty as usize] -= 1;
                    keep.push(ty);
                }
            }
            self.tasks[b] = keep;
            if held[b] == 0 && self.tasks[b].is_empty() {
                self.team[b] = None;
            }
        }
        // 2. New chunks: trucks by readiness; nearest suitable bot, nearest-neighbour tour.
        let near_cell = |st: &Store, from: u16, ty: u8| -> (f64, u16, usize) {
            let mut best = (INF, from, usize::MAX);
            for &item in &st.items_by_type[ty as usize] {
                for &c in &st.access[item] {
                    let d = st.d(from, c);
                    if d < best.0 {
                        best = (d, c, item);
                    }
                }
            }
            best
        };
        let mut order_tr: Vec<usize> = (0..ntr).filter(|&t| p.need[t].is_some()).collect();
        order_tr.sort_by(|a, b| p.ready[*a].partial_cmp(&p.ready[*b]).unwrap());
        let chunk_max = tune_i("TEAM_CHUNK", 3) as usize;
        for &tr in &order_tr {
            loop {
                let mut units: Vec<u8> = vec![];
                for ty in 0..NT {
                    for _ in 0..left[tr][ty].max(0) {
                        units.push(ty as u8);
                    }
                }
                if units.is_empty() {
                    break;
                }
                // Candidate bots: free with room, or this truck's carriers with room and no tasks.
                let mut best: Option<(f64, usize)> = None;
                for b in 0..nb {
                    let room = CAPACITY as usize - p.inv_list[b].len();
                    let ok = room > 0 && self.tasks[b].is_empty() && (self.team[b].is_none() || self.team[b] == Some(tr));
                    if !ok {
                        continue;
                    }
                    let d = units.iter().map(|&ty| near_cell(st, p.pos[b], ty).0).fold(INF, f64::min);
                    let d = d + if self.team[b].is_none() { 0.0 } else { tune_f("TEAM_TOPUP", 0.0) };
                    if best.map(|x| d < x.0).unwrap_or(true) {
                        best = Some((d, b));
                    }
                }
                let Some((d, b)) = best else { break };
                if d == INF {
                    break;
                }
                let mut room = (CAPACITY as usize - p.inv_list[b].len()).min(chunk_max);
                if tune_i("TEAM_V2", 0) == 1 {
                    // At most 3 carriers per order (one per load cell): chunks of ceil(n/slots).
                    let carriers = (0..nb).filter(|&x| self.team[x] == Some(tr)).count();
                    let slots = 3usize.saturating_sub(carriers).max(1);
                    let total = units.len();
                    room = room.max(1).min(((total + slots - 1) / slots).max(1)).max(if total >= 2 * slots { 2 } else { 1 });
                    room = room.min(CAPACITY as usize - p.inv_list[b].len());
                }
                let mut cur = p.pos[b];
                let mut got = vec![];
                while got.len() < room && !units.is_empty() {
                    let (k, (_, c, _)) = units.iter().enumerate().map(|(k, &ty)| (k, near_cell(st, cur, ty)))
                        .min_by(|a, b2| a.1.0.partial_cmp(&b2.1.0).unwrap()).unwrap();
                    let ty = units.remove(k);
                    left[tr][ty as usize] -= 1;
                    got.push(ty);
                    cur = c;
                }
                self.team[b] = Some(tr);
                self.tasks[b].extend(got);
            }
        }
        // 3. Intents.
        let mut intents = vec![Intent::Act(Action::Wait); nb];
        for b in 0..nb {
            let pb = p.pos[b];
            if let Some(here) = st.here_truck(pb) {
                if p.tstate[here] == "docked" {
                    if let Some(nd) = p.need[here] {
                        if p.inv_list[b].iter().any(|&ty| nd[ty as usize] > 0) {
                            intents[b] = Intent::Act(Action::Load);
                            continue;
                        }
                    }
                }
            }
            if !self.tasks[b].is_empty() {
                // Next pick: the task type with the nearest shelf.
                let (k, (_, cell, _)) = if tune_i("TEAM_V2", 0) == 1 {
                    (0, near_cell(st, pb, self.tasks[b][0]))
                } else {
                    self.tasks[b].iter().enumerate().map(|(k, &ty)| (k, near_cell(st, pb, ty)))
                        .min_by(|a, b2| a.1.0.partial_cmp(&b2.1.0).unwrap()).unwrap()
                };
                let ty = self.tasks[b][k];
                let adjacent = st.items_by_type[ty as usize].iter().copied().find(|&i| st.access[i].contains(&pb));
                if let Some(it) = adjacent {
                    intents[b] = Intent::Act(Action::Pick(it));
                    self.tasks[b].remove(k);
                } else {
                    intents[b] = Intent::Go { goals: vec![cell], hold: 2, rank: 1 };
                }
                continue;
            }
            if let Some(tr) = self.team[b] {
                let (dd, _) = st.d_load(pb, tr);
                let r = p.ready[tr];
                if tune_i("TEAM_V2", 0) == 1 {
                    // Each carrier waits on its own load cell (team members take cells in bot order).
                    let mut cells = st.load_cells[tr].clone();
                    cells.sort();
                    let mates: Vec<usize> = (0..nb).filter(|&x| self.team[x] == Some(tr) && self.tasks[x].is_empty()).collect();
                    let k = mates.iter().position(|&x| x == b).unwrap_or(0);
                    let goal = if cells.contains(&pb) { pb } else { cells[k % cells.len()] };
                    intents[b] = Intent::Go { goals: vec![goal], hold: horizon + 2, rank: if r == 0.0 { 0 } else { 2 } };
                    continue;
                }
                if st.load_cells[tr].contains(&pb) {
                    intents[b] = Intent::Go { goals: vec![pb], hold: horizon + 2, rank: 0 };
                } else if r - dd * *STAGE_F > self.cfg.stage_margin {
                    let goals = if st.staging_mask[tr][pb as usize] { vec![pb] } else { st.staging[tr].clone() };
                    intents[b] = Intent::Go { goals, hold: horizon + 2, rank: 3 };
                } else {
                    let mut cells = st.load_cells[tr].clone();
                    cells.sort();
                    let hold = f64::max(2.0, r - dd + 2.0).min(*APPROACH_HOLD); // APPROACH_HOLD: cap the free-goal window
                    intents[b] = Intent::Go { goals: cells, hold: hold as i64, rank: if r == 0.0 { 0 } else { 2 } };
                }
                continue;
            }
            intents[b] = Intent::Go { goals: self.park_goals(pb, self.cfg.central_park), hold: horizon + 2, rank: 4 };
        }
        // 4. Movement: same prioritized planning as the fleet planner.
        let movers: Vec<usize> = (0..nb).filter(|&b| matches!(intents[b], Intent::Go { .. })).collect();
        for &b in &movers {
            if let Intent::Go { rank, .. } = intents[b] {
                if rank <= 1 {
                    self.starve[b] += 1;
                }
            }
        }
        let mut keyed: Vec<(f64, f64, usize)> = movers.iter().map(|&b| {
            let Intent::Go { goals, rank, .. } = &intents[b] else { unreachable!() };
            let jitter = if self.stuck[b] > 3 { self.rng.random() * tune_f("JITTER", 3.0) } else { 0.0 };
            let togo = if *rank <= 1 { hget(&self.store.as_ref().unwrap().dist_to_set(goals), p.pos[b]).unwrap_or(INF) } else { 0.0 };
            (*rank as f64 - (self.stuck[b].min(12) as f64) / 3.0 - self.starve[b] as f64 / 4.0 + jitter, togo, b)
        }).collect();
        keyed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.partial_cmp(&b.1).unwrap()).then(a.2.cmp(&b.2)));
        let mut order: Vec<usize> = keyed.iter().map(|k| k.2).collect();
        let mut acts = vec![];
        for _ in 0..4 {
            let (a, failed) = self.plan_moves(p, &intents, &order, t0);
            acts = a;
            match failed {
                Some(f) if t0.elapsed().as_secs_f64() <= self.cfg.round_budget / 2.0 => {
                    order.retain(|&x| x != f);
                    order.insert(0, f);
                }
                _ => break,
            }
        }
        let mut best_cost = self.plan_cost;
        let tries = if !order.is_empty() { self.cfg.pp_tries } else { 0 };
        for _ in 0..tries {
            if t0.elapsed().as_secs_f64() > self.cfg.pp_budget {
                break;
            }
            let mut alt = order.clone();
            for _ in 0..std::cmp::max(1, alt.len() / 4) {
                let i = self.rng.randrange(alt.len());
                let j = (i as i64 - self.rng.randint(1, 3)).max(0) as usize;
                let x = alt.remove(i);
                alt.insert(j, x);
            }
            let (a2, f2) = self.plan_moves(p, &intents, &alt, t0);
            if f2.is_none() && self.plan_cost < best_cost {
                best_cost = self.plan_cost;
                acts = a2;
                order = alt;
            }
        }
        acts
    }

    fn fleet(&mut self, p: &Parsed, t0: Instant) -> Vec<Action> {
        let nb = p.pos.len();
        let ntr = p.need.len();
        let horizon = self.cfg.horizon as i64;
        let need = &p.need;
        let mut remaining: Vec<TC> = need.iter().map(|n| n.unwrap_or([0; NT])).collect();
        // PLAN_PURE: keep the first (traffic-free) distance table for the task assignment.
        if *PLAN_PURE && self.dist_plain.is_empty() {
            self.dist_plain = self.store.as_ref().unwrap().dist.clone();
        }
        // TRAFFIC (default on for 20+ bots): contraflow step costs from last round's planned paths.
        if tune_i("TRAFFIC", if nb >= 20 { 1 } else { 0 }) == 1 && !self.flow_paths.is_empty() {
            let (fw, cw, th) = (tune_f("TRAFFIC_F", 0.0), tune_f("TRAFFIC_C", 1.0), tune_i("TRAFFIC_H", 10) as usize);
            let paths = self.flow_paths.clone();
            self.store.as_mut().unwrap().set_traffic(&paths, th, fw, cw);
        }
        // Observed trip lengths and order sizes feed the rollout model (ROLL).
        if self.last_tstate.len() != ntr {
            self.last_tstate = vec![String::new(); ntr];
            self.last_order_len = vec![0; ntr];
        }
        for tr in 0..ntr {
            if p.tstate[tr] == "leaving" && self.last_tstate[tr] != "leaving" {
                self.trip_obs.push((p.rub[tr] - 2).max(1) as i32);
            }
            if p.req_len[tr] > 0 && p.tstate[tr] != "leaving" && (self.last_tstate[tr] == "leaving" || self.last_order_len[tr] == 0) {
                self.size_obs.push(p.req_len[tr]);
            }
            self.last_tstate[tr] = p.tstate[tr].clone();
            self.last_order_len[tr] = p.req_len[tr];
        }

        // 1. Commit carried items to trucks. Last round's commitments stand while still
        // needed (stops flip-flopping); the rest go earliest-delivery first.
        let mut held = vec![[0i32; MAXTR]; nb];
        let mut commit: Vec<Vec<((u8, usize), i32)>> = vec![vec![]; nb];
        let mut loose = vec![];
        fn add(v: &mut Vec<((u8, usize), i32)>, k: (u8, usize), n: i32) {
            if let Some(e) = v.iter_mut().find(|e| e.0 == k) {
                e.1 += n;
            } else {
                v.push((k, n));
            }
        }
        for b in 0..nb {
            let mut prev = self.held_pref[b].clone();
            for (idx, &ty) in p.inv_list[b].iter().enumerate() {
                let tr = prev.iter().find(|e| e.0.0 == ty && e.1 > 0 && remaining[e.0.1][ty as usize] > 0).map(|x| x.0.1);
                let Some(tr) = tr else {
                    loose.push((b, idx, ty));
                    continue;
                };
                add(&mut prev, (ty, tr), -1);
                remaining[tr][ty as usize] -= 1;
                held[b][tr] += 1;
                add(&mut commit[b], (ty, tr), 1);
            }
        }
        let st = self.store.as_ref().unwrap();
        let mut cands = vec![];
        for &(b, idx, ty) in &loose {
            for tr in 0..ntr {
                if matches!(stocker_of(b), Some(tt) if tt != tr) {
                    continue; // a stocker's items are only for its own truck
                }
                if let Some(nd) = need[tr] {
                    if nd[ty as usize] > 0 {
                        let (dd, _) = st.d_load(p.pos[b], tr);
                        cands.push((f64::max(dd, p.ready[tr]), b, idx, tr, ty));
                    }
                }
            }
        }
        cands.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then((a.1, a.2, a.3, a.4).cmp(&(b.1, b.2, b.3, b.4))));
        let mut used = std::collections::HashSet::new();
        for &(_, b, idx, tr, ty) in &cands {
            if used.contains(&(b, idx)) || remaining[tr][ty as usize] <= 0 {
                continue;
            }
            used.insert((b, idx));
            remaining[tr][ty as usize] -= 1;
            held[b][tr] += 1;
            add(&mut commit[b], (ty, tr), 1);
        }
        // DUP: a duplicate carrier holding the type takes the commitment when it is nearer the bay.
        if self.dup.len() != nb {
            self.dup = vec![None; nb];
        }
        for b in 0..nb {
            let Some((tr, ty)) = self.dup[b] else { continue };
            if !p.inv_list[b].contains(&ty) {
                continue;
            }
            if commit[b].iter().any(|e| e.0 == (ty, tr) && e.1 > 0) {
                continue;
            }
            let my = st.d_load(p.pos[b], tr).0;
            let other = (0..nb).filter(|&o| o != b && commit[o].iter().any(|e| e.0 == (ty, tr) && e.1 > 0))
                .min_by(|&x, &y| st.d_load(p.pos[x], tr).0.partial_cmp(&st.d_load(p.pos[y], tr).0).unwrap());
            if let Some(o) = other {
                if my < st.d_load(p.pos[o], tr).0 {
                    add(&mut commit[o], (ty, tr), -1);
                    held[o][tr] -= 1;
                    add(&mut commit[b], (ty, tr), 1);
                    held[b][tr] += 1;
                }
            }
        }
        self.held_pref = commit;

        // 2. Regret-insertion assignment (+ LNS), warm-started from last round's routes.
        // Home trucks: bot id i serves the i-th truck by id, round robin (soft: TRUCK_W).
        let home: Vec<usize> = {
            let mut ids: Vec<(i64, usize)> = st.truck_ids.iter().enumerate().map(|(k, &id)| (id, k)).collect();
            ids.sort();
            p.ids.iter().map(|&id| ids[id as usize % ids.len()].1).collect()
        };
        // Urgent carriers: holding items for a truck that is docked or due within URGENT_K rounds
        // of the bot's walk to it. They deliver first; no new pickups are planned before that load.
        let urgent: Vec<Option<usize>> = (0..nb).map(|b| {
            if *URGENT_DOCKED {
                // The nearest docked truck this bot carries items for.
                return (0..ntr).filter(|&t| held[b][t] > 0 && p.ready[t] == 0.0).map(|t| (st.d_load(p.pos[b], t).0, t))
                    .min_by(|a, b2| a.0.partial_cmp(&b2.0).unwrap()).map(|x| x.1);
            }
            if self.cfg.urgent_k < 0.0 {
                return None;
            }
            // Only trucks still away: for docked ones the route model already charges every detour.
            (0..ntr).filter(|&t| held[b][t] > 0 && p.ready[t] > 0.0).map(|t| (p.ready[t] - st.d_load(p.pos[b], t).0, t))
                .filter(|x| x.0 <= self.cfg.urgent_k)
                .min_by(|a, b2| a.0.partial_cmp(&b2.0).unwrap()).map(|x| x.1)
        }).collect();
        let deadline = t0 + std::time::Duration::from_secs_f64(self.cfg.assign_budget);
        // PHANTOM: guessed next orders. Slot ntr + t stands for truck t's next order (one sampled order,
        // fixed until truck t completes); its ready time is an estimate of that truck's next return.
        // Guessed units are planned only when cheap; picked ones are carried until the truck completes,
        // then they are ordinary spare items.
        let ph = tune_i("PHANTOM", 0) == 1;
        let ntr_all = if ph { 2 * ntr } else { ntr };
        if self.ph_hold.len() != nb {
            self.ph_hold = vec![vec![]; nb];
        }
        if self.solo_done.len() != ntr {
            self.solo_done = vec![0; ntr];
            self.solo_prev = vec![String::new(); ntr];
        }
        for t in 0..ntr {
            if p.tstate[t] == "leaving" && self.solo_prev[t] != "leaving" {
                self.solo_done[t] += 1;
            }
            self.solo_prev[t] = p.tstate[t].clone();
        }
        let mut ready_all: Vec<f64> = p.ready.clone();
        let mut ph_left: Vec<TC> = vec![[0; NT]; ntr];
        if ph {
            let trip_mean = if self.trip_obs.is_empty() { 14.0 } else { self.trip_obs.iter().sum::<i32>() as f64 / self.trip_obs.len() as f64 + 2.0 };
            let sizes = if self.size_obs.is_empty() { vec![3usize, 5] } else { self.size_obs.clone() };
            let (lo, hi) = (*sizes.iter().min().unwrap(), *sizes.iter().max().unwrap());
            let types: Vec<usize> = (0..st.items_by_type.len().min(NT)).filter(|&t| !st.items_by_type[t].is_empty()).collect();
            for t in 0..ntr {
                let rem: i16 = remaining[t].iter().map(|&x| x.max(0)).sum();
                ready_all.push(p.ready[t] + tune_f("PH_DELAY", 3.0) * rem as f64 + trip_mean);
                let mut r = Rng(0xA5A5_5A5A_1234_5678 ^ ((t as u64 + 1) * 7919) ^ ((self.solo_done[t] as u64 + 1) * 104_729));
                let n = lo + r.randrange(hi - lo + 1);
                for _ in 0..n {
                    ph_left[t][types[r.randrange(types.len())]] += 1;
                }
            }
            // Carried guessed items: keep those whose truck has not completed since, if still held loose.
            for b in 0..nb {
                let mut free: TC = [0; NT];
                for &ty in &p.inv_list[b] {
                    free[ty as usize] += 1;
                }
                for e in &self.held_pref[b] {
                    free[e.0.0 as usize] -= e.1 as i16;
                }
                let solo_done = &self.solo_done;
                self.ph_hold[b].retain(|&(ty, t, g)| {
                    let ok = g == solo_done[t] && free[ty as usize] > 0;
                    if ok {
                        free[ty as usize] -= 1;
                    }
                    ok
                });
                for &(ty, t, _) in &self.ph_hold[b] {
                    held[b][ntr + t] += 1;
                    ph_left[t][ty as usize] -= 1;
                }
            }
        }
        // Q_W / QR_W: last round's routes give every bot's planned truck arrivals (route model).
        let qarr: Vec<(usize, usize, f64)> = if *Q_W > 0.0 || *QR_W > 0.0 {
            let mut v = vec![];
            for b in 0..nb.min(self.routes.len()) {
                let (mut t, mut cur) = (0.0, p.pos[b]);
                for s in &self.routes[b] {
                    match *s {
                        Stop::P { cell, .. } => {
                            t += st.d(cur, cell) + 1.0;
                            cur = cell;
                        }
                        Stop::L { tr } => {
                            let tr = tr as usize;
                            if tr >= ntr {
                                break;
                            }
                            let (dd, lc) = st.d_load(cur, tr);
                            t = f64::max(t + dd, p.ready[tr]) + 1.0;
                            if let Some(lc) = lc {
                                cur = lc;
                            }
                            v.push((b, tr, t));
                        }
                    }
                }
            }
            v
        } else {
            vec![]
        };
        let saved_dist = if *PLAN_PURE && !self.dist_plain.is_empty() {
            let st = self.store.as_mut().unwrap();
            Some(std::mem::replace(&mut st.dist, self.dist_plain.clone()))
        } else {
            None
        };
        let st = self.store.as_ref().unwrap();
        let new_routes = {
            let mut ra = Regret {
                st,
                ready: &ready_all,
                cache: HashMap::new(),
                pos: p.pos.clone(),
                held: held.clone(),
                base_load: p.inv_list.iter().map(|l| l.len() as i32).collect(),
                room: p.inv_list.iter().enumerate().map(|(b, l)| if b >= tune_i("ACTIVE", 999) as usize || stocker_of(b).is_some() { 0 } else {
                    let r = CAPACITY - l.len() as i32 + CAPACITY * (tune_i("TRIPS", if nb <= 3 { 2 } else { 1 }) as i32 - 1);
                    // PICK_CAP: while round < CAP_ROUNDS, at most this many planned picks per bot (spread the start).
                    if p.round < tune_i("CAP_ROUNDS", 0) { r.min(tune_i("PICK_CAP", 3) as i32) } else { r }
                }).collect(),
                type_dist: HashMap::new(),
                routes: vec![vec![]; nb],
                arrivals: vec![vec![-1.0; nb]; ntr_all],
                open: vec![],
                home: home.clone(),
                load_w: self.cfg.load_w,
                travel: self.cfg.travel,
                ready_pad: self.cfg.ready_pad,
                urgent: urgent.clone(),
                truck_w: self.cfg.truck_w,
                lc_map: (0..ntr_all).map(|t| t % ntr).collect(),
                tw: (0..ntr_all).map(|t| if t < ntr {
                    // TW: comma list of per-truck completion weights (default all 1).
                    std::env::var("GB_TW").ok().and_then(|v| v.split(',').nth(t).and_then(|x| x.trim().parse::<f64>().ok())).unwrap_or(1.0)
                } else { tune_f("PH_W", 0.3) }).collect(),
                ph_from: ntr,
                ph_max: tune_f("PH_MAX", 4.0),
                // AISLE: bot i's home aisle = i x aisles / bots (spread evenly; user idea).
                aisle_home: (0..nb).map(|b| if st.n_aisles > 0 { (b * st.n_aisles / nb) as i16 } else { -1 }).collect(),
                aisle_w: tune_f("AISLE_W", 0.0),
                qarr: qarr.clone(),
                prev_units: if *SWITCH_W > 0.0 { self.routes.iter().map(|r| r.iter().filter_map(|s| match *s { Stop::P { typ, tr, .. } => Some((tr, typ)), _ => None }).collect()).collect() } else { vec![] },
            };
            let mut left: Vec<TC> = remaining.iter().enumerate().map(|(tr, c)| {
                let mut x = *c;
                x.iter_mut().for_each(|v| *v = (*v).max(0));
                if *ENDGAME && p.ready[tr] >= (p.max_rounds - p.round) as f64 - 1.0 {
                    x = [0; NT]; // ENDGAME: no (kept) picks for a truck that cannot dock in time
                }
                x
            }).collect();
            if ph {
                for t in 0..ntr {
                    let mut x = ph_left[t];
                    x.iter_mut().for_each(|v| *v = (*v).max(0));
                    left.push(x);
                }
            }
            for b in 0..nb {
                let mut kept: Vec<Stop> = vec![];
                let mut picks = 0;
                for s in &self.routes[b] {
                    match *s {
                        Stop::P { typ, tr, item, .. } => {
                            if picks < ra.room[b] && (tr as usize) < left.len() && left[tr as usize][typ as usize] > 0 && !st.access[item as usize].is_empty() {
                                left[tr as usize][typ as usize] -= 1;
                                let cell = *st.access[item as usize].iter().min_by(|&&a, &&c| st.d(p.pos[b], a).partial_cmp(&st.d(p.pos[b], c)).unwrap()).unwrap();
                                kept.push(Stop::P { typ, tr, item, cell });
                                picks += 1;
                            }
                        }
                        Stop::L { tr } => {
                            let used_tr = held[b][tr as usize] > 0 || kept.iter().any(|k| matches!(k, Stop::P { tr: t, .. } if *t == tr));
                            if used_tr && !kept.contains(s) {
                                kept.push(*s);
                            }
                        }
                    }
                }
                for tr in 0..ntr_all {
                    if held[b][tr] > 0 && !kept.contains(&Stop::L { tr: tr as u8 }) {
                        kept.push(Stop::L { tr: tr as u8 });
                    }
                }
                let pick_list: Vec<Stop> = kept.iter().copied().filter(|s| matches!(s, Stop::P { .. })).collect();
                for s in pick_list {
                    let Stop::P { tr, .. } = s else { continue };
                    let i = kept.iter().position(|k| *k == s).unwrap();
                    if !kept[i..].contains(&Stop::L { tr }) {
                        kept.push(Stop::L { tr });
                    }
                }
                if let Some(u) = urgent[b] {
                    if let Some(i) = kept.iter().position(|s| *s == Stop::L { tr: u as u8 }) {
                        if *URGENT_DOCKED {
                            // Other trucks' picks before the urgent load move after it.
                            let (mut head, mut moved) = (vec![], vec![]);
                            for (k, st_) in kept[..i].iter().enumerate() {
                                let _ = k;
                                match st_ {
                                    Stop::P { tr, .. } if *tr as usize != u => moved.push(*st_),
                                    _ => head.push(*st_),
                                }
                            }
                            head.push(kept[i]);
                            head.extend(moved);
                            head.extend(kept[i + 1..].iter().copied());
                            kept = head;
                        } else {
                            let l = kept.remove(i);
                            kept.insert(0, l);
                        }
                    }
                }
                let mut stops = kept.clone();
                if ra.route(b, &stops).1 == INF {
                    // Previous order no longer valid: rebuild loads, drop kept picks.
                    for s in &kept {
                        if let Stop::P { typ, tr, .. } = *s {
                            left[tr as usize][typ as usize] += 1;
                        }
                    }
                    stops = ra.initial(b);
                } else if self.routes[b].is_empty() && !stops.iter().any(|s| matches!(s, Stop::P { .. })) {
                    stops = ra.initial(b);
                }
                ra.commit(b, stops);
            }
            // JIT: a not-docked truck's unit is released to the planner only once the fastest bot would
            // arrive no more than JIT rounds before the truck docks (bots stay free for docked trucks).
            let jit = if tune_i("JIT_REG", 1) == 1 { *JIT } else { -1.0 };
            let jit_f = *JIT_F;
            let mut release = vec![[true; NT]; ntr_all];
            if jit >= 0.0 {
                for tr in 0..ntr.min(ntr_all) {
                    if p.ready[tr] <= 0.0 {
                        continue;
                    }
                    for ty in 0..NT {
                        if left[tr][ty] <= 0 || ty >= st.items_by_type.len() {
                            continue;
                        }
                        let mut est = INF;
                        for &it in &st.items_by_type[ty] {
                            for &c in &st.access[it] {
                                let dl = st.d_load(c, tr).0;
                                for b in 0..nb {
                                    let v = st.d(p.pos[b], c) + 1.0 + dl;
                                    if v < est {
                                        est = v;
                                    }
                                }
                            }
                        }
                        if p.ready[tr] - jit_f * est > jit {
                            release[tr][ty] = false;
                        }
                    }
                }
            }
            // ENDGAME: a truck that cannot dock before the game ends gets no new picks.
            if *ENDGAME {
                let rounds_left = (p.max_rounds - p.round) as f64;
                for tr in 0..ntr.min(ntr_all) {
                    if p.ready[tr] >= rounds_left - 1.0 {
                        release[tr] = [false; NT];
                    }
                }
            }
            let mut units = vec![];
            for tr in 0..ntr_all {
                for ty in 0..NT {
                    if !release[tr][ty] {
                        continue;
                    }
                    for _ in 0..left[tr][ty] {
                        units.push((tr as u8, ty as u8));
                    }
                }
            }
            ra.open = ra.repair(units, deadline);
            let mut score = ra.total();
            loop {
                if Instant::now() + std::time::Duration::from_micros(2000) >= deadline {
                    break;
                }
                let planned: Vec<(usize, usize)> = (0..nb).flat_map(|b| {
                    ra.routes[b].iter().enumerate().filter(|(_, s)| matches!(s, Stop::P { .. })).map(move |(i, _)| (b, i)).collect::<Vec<_>>()
                }).collect();
                if planned.len() < 2 {
                    break;
                }
                let saved = (ra.routes.clone(), ra.arrivals.clone(), ra.open.clone());
                let mut chosen: Vec<(usize, usize)> = self.rng.sample(planned.len(), planned.len().min(3)).into_iter().map(|k| planned[k]).collect();
                chosen.sort_by_key(|x| std::cmp::Reverse(x.1));
                let mut removed = vec![];
                for (b, i) in chosen {
                    if let Stop::P { typ, tr, .. } = ra.routes[b][i] {
                        removed.push((tr, typ));
                        ra.remove_pick(b, i);
                    }
                }
                let mut units = removed;
                units.extend(ra.open.iter().copied());
                ra.open = ra.repair(units, deadline);
                let new_score = ra.total();
                if new_score < score - 1e-9 {
                    score = new_score;
                } else {
                    ra.routes = saved.0;
                    ra.arrivals = saved.1;
                    ra.open = saved.2;
                }
            }
            if tune_i("DEBUG_ARR", 0) == 1 {
                for tr in 0..ntr {
                    if need[tr].is_some() && p.ready[tr] <= 15.0 {
                        let m = ra.arrivals[tr].iter().cloned().fold(-1.0, f64::max);
                        log(&format!("ARR {} {} {} {:.1} {}", p.round, tr, p.ready[tr], m, ra.open.iter().filter(|u| u.0 as usize == tr).count()));
                    }
                }
            }
            let roll_k = tune_i("ROLL", 0) as usize;
            if roll_k > 1 {
                // Candidates: the LNS result plus perturbed variants (random destroy + repair).
                let mut cands: Vec<Vec<Vec<Stop>>> = vec![ra.routes.clone()];
                let destroy = tune_i("ROLL_DESTROY", 3) as usize;
                for _ in 1..roll_k {
                    let planned: Vec<(usize, usize)> = (0..nb).flat_map(|b| {
                        ra.routes[b].iter().enumerate().filter(|(_, s)| matches!(s, Stop::P { .. })).map(move |(i, _)| (b, i)).collect::<Vec<_>>()
                    }).collect();
                    if planned.is_empty() {
                        break;
                    }
                    let saved = (ra.routes.clone(), ra.arrivals.clone(), ra.open.clone());
                    let mut chosen: Vec<(usize, usize)> = self.rng.sample(planned.len(), planned.len().min(destroy)).into_iter().map(|k| planned[k]).collect();
                    chosen.sort_by_key(|x| std::cmp::Reverse(x.1));
                    let mut removed = vec![];
                    for (b, i) in chosen {
                        if let Stop::P { typ, tr, .. } = ra.routes[b][i] {
                            removed.push((tr, typ));
                            ra.remove_pick(b, i);
                        }
                    }
                    // Repair in random order (no regret) so variants differ.
                    let n = removed.len();
                    for k in (1..n).rev() {
                        let j = self.rng.randrange(k + 1);
                        removed.swap(k, j);
                    }
                    for u in removed {
                        let (best, _) = ra.best_insertions(u);
                        if let Some(bid) = best.1 {
                            ra.commit(bid, best.2);
                        }
                    }
                    cands.push(ra.routes.clone());
                    ra.routes = saved.0;
                    ra.arrivals = saved.1;
                    ra.open = saved.2;
                }
                // Rollout state.
                let mut inv0: Vec<Vec<(u8, i8)>> = vec![vec![]; nb];
                for b in 0..nb {
                    let mut c = self.held_pref[b].clone();
                    for &ty in &p.inv_list[b] {
                        let tr = c.iter_mut().find(|e| e.0.0 == ty && e.1 > 0).map(|e| { e.1 -= 1; e.0.1 as i8 }).unwrap_or(-1);
                        inv0[b].push((ty, tr));
                    }
                }
                let types: Vec<u8> = (0..st.items_by_type.len().min(NT)).filter(|&t| !st.items_by_type[t].is_empty()).map(|t| t as u8).collect();
                let model = RollModel { st, trips: self.trip_obs.clone(), sizes: self.size_obs.clone(), types };
                let scen = tune_i("ROLL_S", 3) as u64;
                let h = tune_i("ROLL_H", 40) as i32;
                let first_len = tune_i("ROLL_FIRST", 5) as i32;
                let replan = tune_i("ROLL_REPLAN", 5) as i32;
                let term = tune_f("ROLL_TERM", 0.5);
                let roll_deadline = Instant::now() + std::time::Duration::from_secs_f64(tune_f("ROLL_BUDGET", 0.15));
                let seed0 = self.rng.next();
                let mut best = (f64::NEG_INFINITY, 0usize);
                for (ci, c) in cands.iter().enumerate() {
                    if ci > 0 && Instant::now() >= roll_deadline {
                        break;
                    }
                    let mut tot = 0.0;
                    for sc in 0..scen {
                        let mut rng = Rng(seed0 ^ (sc.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1));
                        let trucks0: Vec<RTruck> = (0..ntr).map(|tr| match need[tr] {
                            Some(nd) => RTruck { back: p.ready[tr].round() as i32, need: nd },
                            None => {
                                let n = if model.sizes.is_empty() { 4 } else { model.sizes[rng.randrange(model.sizes.len())] };
                                let mut nd = [0i16; NT];
                                for _ in 0..n {
                                    nd[model.types[rng.randrange(model.types.len())] as usize] += 1;
                                }
                                RTruck { back: p.rub[tr].max(1) as i32, need: nd }
                            }
                        }).collect();
                        tot += model.run(&p.pos, &inv0, &trucks0, c, first_len, replan, h, &mut rng, term);
                    }
                    let margin = if ci == 0 { 0.0 } else { tune_f("ROLL_MARGIN", 0.0) * scen as f64 };
                    if tot - margin > best.0 {
                        best = (tot - margin, ci);
                    }
                }
                if best.1 != 0 {
                    self.roll_switch += 1;
                }
                if p.round % 100 == 99 {
                    log(&format!("roll: round {} switched {} cands {} trips {} sizes {}", p.round, self.roll_switch, cands.len(), self.trip_obs.len(), self.size_obs.len()));
                }
                ra.routes = cands[best.1].clone();
            }
            ra.routes
        };
        self.routes = new_routes;
        if let Some(d) = saved_dist {
            self.store.as_mut().unwrap().dist = d;
        }
        if tune_i("TOURS", 0) == 1 {
            // TOURS: one truck per trip. Each truck's unclaimed items are split into pick tours of at most the
            // bot's room; a tour goes to the free bot with the best TOUR_LATE_W x lateness + moves per item.
            let st = self.store.as_ref().unwrap();
            let late_w = tune_f("TOUR_LATE_W", 0.1);
            if self.tours.len() != nb {
                self.tours = vec![(-1, vec![]); nb];
                self.tour_inv = p.inv.clone();
            }
            let acc: Vec<Vec<(u16, u16)>> = (0..NT).map(|ty| if ty < st.items_by_type.len() {
                st.items_by_type[ty].iter().flat_map(|&i| st.access[i].iter().map(move |&c| (i as u16, c))).collect()
            } else { vec![] }).collect();
            let tour = |pos: u16, types: &[u8], tr: usize| -> (f64, Vec<(u8, u16, u16)>) {
                let idx: Vec<usize> = (0..types.len()).collect();
                let mut best = (INF, vec![]);
                for perm in permutations(&idx) {
                    let (mut c, mut mv, mut seq) = (pos, 0.0, vec![]);
                    let mut ok = true;
                    for &k in &perm {
                        let ty = types[k];
                        let Some(&(it, cell)) = acc[ty as usize].iter().min_by(|a, b| st.d(c, a.1).partial_cmp(&st.d(c, b.1)).unwrap()) else { ok = false; break };
                        mv += st.d(c, cell);
                        c = cell;
                        seq.push((ty, it, cell));
                    }
                    if !ok {
                        continue;
                    }
                    mv += st.d_load(c, tr).0;
                    if mv < best.0 {
                        best = (mv, seq);
                    }
                }
                best
            };
            // 1. Update tasks: drop picks the bot just made, trim to what is still needed, free finished bots.
            let mut claim: Vec<TC> = vec![[0; NT]; ntr];
            let mut holds = vec![0i16; nb];
            for b in 0..nb {
                let tr = self.tours[b].0;
                let picks = &mut self.tours[b].1;
                for ty in 0..NT {
                    let gained = p.inv[b][ty] - self.tour_inv[b][ty];
                    for _ in 0..gained.max(0) {
                        if let Some(i) = picks.iter().position(|&x| x as usize == ty) {
                            picks.remove(i);
                        }
                    }
                }
                if tr < 0 {
                    continue;
                }
                let tru = tr as usize;
                let Some(nd) = need[tru] else {
                    self.tours[b] = (-1, vec![]);
                    continue;
                };
                for ty in 0..NT {
                    let h = p.inv[b][ty].min(nd[ty] - claim[tru][ty]).max(0);
                    claim[tru][ty] += h;
                    holds[b] += h;
                }
            }
            // Free bots holding needed items claim them before anyone's planned picks.
            let mut trs0: Vec<usize> = (0..ntr).filter(|&t| need[t].is_some()).collect();
            trs0.sort_by(|a, b| p.ready[*a].partial_cmp(&p.ready[*b]).unwrap());
            for b in 0..nb {
                if self.tours[b].0 >= 0 || p.inv_list[b].is_empty() {
                    continue;
                }
                for &t in &trs0 {
                    let nd = need[t].unwrap();
                    let mut h = 0;
                    for ty in 0..NT {
                        let x = p.inv[b][ty].min(nd[ty] - claim[t][ty]).max(0);
                        claim[t][ty] += x;
                        h += x;
                    }
                    if h > 0 {
                        self.tours[b] = (t as i32, vec![]);
                        holds[b] = h;
                        break;
                    }
                }
            }
            for b in 0..nb {
                let (tr, picks) = self.tours[b].clone();
                if tr < 0 {
                    continue;
                }
                let tru = tr as usize;
                let nd = need[tru].unwrap();
                let hold = holds[b];
                let mut keep = vec![];
                for &ty in &picks {
                    if claim[tru][ty as usize] < nd[ty as usize] {
                        claim[tru][ty as usize] += 1;
                        keep.push(ty);
                    }
                }
                self.tours[b] = if keep.is_empty() && hold == 0 { (-1, vec![]) } else { (tr, keep) };
            }
            self.tour_inv = p.inv.clone();
            // 2. Assign unclaimed items, earliest truck first.
            let mut trs: Vec<usize> = (0..ntr).filter(|&t| need[t].is_some()).collect();
            trs.sort_by(|a, b| p.ready[*a].partial_cmp(&p.ready[*b]).unwrap());
            for &tr in &trs {
                let nd = need[tr].unwrap();
                let mut un: Vec<u8> = vec![];
                for ty in 0..NT {
                    for _ in 0..(nd[ty] - claim[tr][ty]).max(0) {
                        un.push(ty as u8);
                    }
                }
                while !un.is_empty() {
                    let mut best: Option<(f64, usize, Vec<u8>, Vec<u8>)> = None;
                    for b in 0..nb {
                        if self.tours[b].0 >= 0 {
                            continue;
                        }
                        // Loose items of needed types count for free.
                        let mut rest = un.clone();
                        let mut base = vec![];
                        for &ty in &p.inv_list[b] {
                            if let Some(i) = rest.iter().position(|&x| x == ty) {
                                base.push(ty);
                                rest.remove(i);
                            }
                        }
                        let room = CAPACITY as usize - p.inv_list[b].len();
                        let kmax = room.min(rest.len());
                        let mut seen = std::collections::HashSet::new();
                        for k in (0..=kmax).rev() {
                            if k == 0 && base.is_empty() {
                                continue;
                            }
                            if *TOUR_FULL && k < kmax {
                                continue; // TOUR_FULL: only full tours (fewer bay-row visits)
                            }
                            // combinations of size k from rest
                            let n = rest.len();
                            let mut idx: Vec<usize> = (0..k).collect();
                            loop {
                                let mut grp: Vec<u8> = idx.iter().map(|&i| rest[i]).collect();
                                grp.sort();
                                if seen.insert(grp.clone()) {
                                    let (mv, _) = tour(p.pos[b], &grp, tr);
                                    if mv < INF {
                                        let cnt = (grp.len() + base.len()) as f64;
                                        let late = (mv + grp.len() as f64 - p.ready[tr]).max(0.0);
                                        let early = p.ready[tr] - *JIT_F * (mv + grp.len() as f64);
                                        if *JIT >= 0.0 && early > *JIT {
                                            // JIT: too early to start this tour; leave it for a later round.
                                        } else {
                                        let score = late_w * late + (mv + grp.len() as f64) / cnt;
                                        if best.as_ref().map(|x| score < x.0).unwrap_or(true) {
                                            best = Some((score, b, grp, base.clone()));
                                        }
                                        }
                                    }
                                }
                                // next combination
                                let mut i = k;
                                let mut moved = false;
                                while i > 0 {
                                    i -= 1;
                                    if idx[i] < n - k + i {
                                        idx[i] += 1;
                                        for j in i + 1..k {
                                            idx[j] = idx[j - 1] + 1;
                                        }
                                        moved = true;
                                        break;
                                    }
                                }
                                if !moved {
                                    break;
                                }
                            }
                        }
                    }
                    let Some((_, b, grp, base)) = best else { break };
                    for ty in base.iter().chain(grp.iter()) {
                        if let Some(i) = un.iter().position(|x| x == ty) {
                            un.remove(i);
                        }
                    }
                    self.tours[b] = (tr as i32, grp);
                }
            }
            // 3. Routes and commitments for the movement layer.
            let mut hp: Vec<Vec<((u8, usize), i32)>> = vec![vec![]; nb];
            let mut claim2: Vec<TC> = vec![[0; NT]; ntr];
            for b in 0..nb {
                held[b] = [0; MAXTR];
                let (tr, picks) = self.tours[b].clone();
                if tr < 0 {
                    self.routes[b] = vec![];
                    continue;
                }
                let tr = tr as usize;
                let nd = need[tr].unwrap();
                for ty in 0..NT {
                    let h = p.inv[b][ty].min(nd[ty] - claim2[tr][ty]).max(0);
                    if h > 0 {
                        claim2[tr][ty] += h;
                        held[b][tr] += h as i32;
                        hp[b].push(((ty as u8, tr), h as i32));
                    }
                }
                let (_, seq) = tour(p.pos[b], &picks, tr);
                let mut r: Vec<Stop> = seq.iter().map(|&(ty, it, c)| Stop::P { typ: ty, tr: tr as u8, item: it, cell: c }).collect();
                r.push(Stop::L { tr: tr as u8 });
                self.routes[b] = r;
            }
            self.held_pref = hp;
            if tune_i("TOUR_DEBUG", 0) < 0 {
                if self.tour_dock.len() != ntr {
                    self.tour_dock = vec![0; ntr];
                }
                for t in 0..ntr {
                    self.tour_dock[t] = if p.tstate[t] == "docked" { self.tour_dock[t] + 1 } else { 0 };
                    if self.tour_dock[t] == 60 {
                        log(&format!("STUCK R{} truck {} need {:?} ready {:?}", p.round, t, need[t].map(|n| (0..NT).filter(|&k| n[k] > 0).map(|k| (k, n[k])).collect::<Vec<_>>()), p.ready));
                        log(&format!("  tours {:?}", self.tours));
                        log(&format!("  inv {:?}", p.inv_list));
                        log(&format!("  pos {:?}", p.pos.iter().map(|&c| st.xy(c)).collect::<Vec<_>>()));
                        log(&format!("  intents-held {:?}", (0..nb).map(|b| held[b][..ntr].to_vec()).collect::<Vec<_>>()));
                    }
                }
            }
            if tune_i("TOUR_DEBUG", 0) > 0 && p.round == tune_i("TOUR_DEBUG", 0) {
                log(&format!("R{} tours {:?} held {:?}", p.round, self.tours, (0..nb).map(|b| held[b][..ntr].to_vec()).collect::<Vec<_>>()));
            }
        }
        if tune_f("DUP_LATE", 0.0) > 0.0 {
            let st = self.store.as_ref().unwrap();
            let late = tune_f("DUP_LATE", 0.0);
            let gain = tune_f("DUP_GAIN", 3.0);
            let horizon_ready = tune_f("DUP_READY", 3.0);
            // Planned arrival per bot at each truck (route model: walk, wait for the truck, load).
            let arrivals = |pos: u16, stops: &[Stop]| -> Arr {
                let mut t = 0.0;
                let mut cur = pos;
                let mut arr = [-1.0; MAXTR];
                for s in stops {
                    match *s {
                        Stop::P { cell, .. } => {
                            t += st.d(cur, cell) + 1.0;
                            cur = cell;
                        }
                        Stop::L { tr } => {
                            let (dd, lc) = st.d_load(cur, tr as usize);
                            t = f64::max(t + dd, p.ready[tr as usize]) + 1.0;
                            if let Some(lc) = lc {
                                cur = lc;
                            }
                            arr[tr as usize] = t;
                        }
                    }
                }
                arr
            };
            let arr: Vec<Arr> = (0..nb).map(|b| arrivals(p.pos[b], &self.routes[b])).collect();
            // Drop finished duplicates (the truck no longer needs the type).
            for b in 0..nb {
                if let Some((tr, ty)) = self.dup[b] {
                    let needed = p.need[tr].map(|n| n[ty as usize] > 0).unwrap_or(false);
                    if !needed {
                        self.dup[b] = None;
                    }
                }
            }
            for tr in 0..ntr {
                let Some(nd) = p.need[tr] else { continue };
                if p.ready[tr] > horizon_ready {
                    continue;
                }
                if (0..nb).any(|b| matches!(self.dup[b], Some((t, _)) if t == tr)) {
                    continue;
                }
                let Some((last, m)) = (0..nb).filter(|&b| arr[b][tr] >= 0.0).map(|b| (b, arr[b][tr]))
                    .max_by(|a, b2| a.1.partial_cmp(&b2.1).unwrap()) else { continue };
                if m - p.ready[tr] < late {
                    continue;
                }
                // Types the last carrier brings to this truck.
                let mut tys: Vec<u8> = self.held_pref[last].iter().filter(|e| e.0.1 == tr && e.1 > 0).map(|e| e.0.0).collect();
                tys.extend(self.routes[last].iter().filter_map(|s| match *s { Stop::P { typ, tr: t, .. } if t as usize == tr => Some(typ), _ => None }));
                let mut best: Option<(f64, usize, u8, usize, u16)> = None;
                for &ty in &tys {
                    if nd[ty as usize] <= 0 {
                        continue;
                    }
                    for b in 0..nb {
                        if !self.routes[b].is_empty() || !p.inv_list[b].is_empty() || self.dup[b].is_some() {
                            continue;
                        }
                        for &item in &st.items_by_type[ty as usize] {
                            for &c in &st.access[item] {
                                let eta = st.d(p.pos[b], c) + 1.0 + st.d_load(c, tr).0 + 1.0;
                                if best.map(|x| eta < x.0).unwrap_or(true) {
                                    best = Some((eta, b, ty, item, c));
                                }
                            }
                        }
                    }
                }
                if let Some((eta, b, ty, item, c)) = best {
                    if eta + gain < m {
                        self.dup[b] = Some((tr, ty));
                        self.routes[b] = vec![Stop::P { typ: ty, tr: tr as u8, item: item as u16, cell: c }, Stop::L { tr: tr as u8 }];
                    }
                }
            }
            // Keep each duplicate's pick on its route until it holds the item.
            for b in 0..nb {
                if let Some((tr, ty)) = self.dup[b] {
                    if !p.inv_list[b].contains(&ty) && !self.routes[b].iter().any(|s| matches!(s, Stop::P { typ, .. } if *typ == ty)) {
                        let mut best: Option<(f64, usize, u16)> = None;
                        for &item in &st.items_by_type[ty as usize] {
                            for &c in &st.access[item] {
                                let d = st.d(p.pos[b], c);
                                if best.map(|x| d < x.0).unwrap_or(true) {
                                    best = Some((d, item, c));
                                }
                            }
                        }
                        if let Some((_, item, c)) = best {
                            self.routes[b] = vec![Stop::P { typ: ty, tr: tr as u8, item: item as u16, cell: c }, Stop::L { tr: tr as u8 }];
                        }
                    }
                }
            }
        }
        self.plans = self.routes.iter().map(|r| r.iter().filter_map(|s| match *s {
            Stop::P { typ, tr, item, .. } => Some((item as usize, typ, tr as usize)),
            _ => None,
        }).collect()).collect();

        // 3. Each bot's immediate action or movement goal.
        let mut intents = vec![Intent::Act(Action::Wait); nb];
        for b in 0..nb {
            let st = self.store.as_ref().unwrap();
            let pb = p.pos[b];
            if let Some(here) = st.here_truck(pb) {
                if p.tstate[here] == "docked" {
                    if let Some(nd) = need[here] {
                        if p.inv_list[b].iter().any(|&ty| nd[ty as usize] > 0) {
                            intents[b] = Intent::Act(Action::Load);
                            continue;
                        }
                    }
                }
            }
            let first_load = match self.routes[b].first() {
                Some(Stop::L { tr }) if (*tr as usize) < ntr && held[b][*tr as usize] > 0 => Some(*tr as usize),
                _ => urgent[b],
            };
            if !self.plans[b].is_empty() && first_load.is_none() {
                let (item0, ty, ptr) = self.plans[b][0];
                let adjacent = st.items_by_type[ty as usize].iter().copied().find(|&i| st.access[i].contains(&pb));
                if let Some(it) = adjacent {
                    intents[b] = Intent::Act(Action::Pick(it));
                    if ptr >= ntr && ptr < 2 * ntr {
                        let g = self.solo_done[ptr - ntr];
                        self.ph_hold[b].push((ty, ptr - ntr, g));
                    }
                    self.plans[b].remove(0);
                    if matches!(self.routes[b].first(), Some(Stop::P { .. })) {
                        self.routes[b].remove(0);
                    }
                } else {
                    let mut g = st.access[item0].clone();
                    g.sort();
                    intents[b] = Intent::Go { goals: g, hold: 2, rank: 1 };
                }
                continue;
            }
            if held[b][..ntr].iter().any(|&n| n > 0) {
                let tr = match first_load {
                    Some(t) => t,
                    None => {
                        let trucks: Vec<usize> = (0..ntr).filter(|&t| held[b][t] > 0).collect();
                        let closing: Vec<usize> = trucks.iter().copied().filter(|&t| remaining[t].iter().all(|&v| v <= 0)).collect();
                        self.route_order(pb, &trucks, &p.ready, &closing)[0]
                    }
                };
                let st = self.store.as_ref().unwrap();
                let (dd, _) = st.d_load(pb, tr);
                let r = p.ready[tr];
                // LC_PRE=R: while the truck is more than R rounds from docking, carriers wait on the aisle
                // cell directly below one of its load cells (off the one-lane bay row), not on the row.
                let pre: Vec<u16> = if *LC_PRE >= 0.0 && r > *LC_PRE {
                    let w = st.w as usize;
                    let mut v: Vec<u16> = st.load_cells[tr].iter().filter_map(|&c| {
                        let below = c as usize + w;
                        if below < st.n && st.walk[below] && !st.load_row[below] { Some(below as u16) } else { None }
                    }).collect();
                    v.sort();
                    v
                } else {
                    vec![]
                };
                if !pre.is_empty() && r - dd * *STAGE_F <= self.cfg.stage_margin + 4.0 {
                    let hold = if r.is_finite() { (r as i64).min(horizon + 2) } else { horizon + 2 };
                    intents[b] = Intent::Go { goals: pre, hold, rank: 2 };
                } else if st.load_cells[tr].contains(&pb) {
                    // LC_HOLD: reserve the load cell only until the truck docks plus LC_HOLD rounds (the bot
                    // loads and leaves), not the whole horizon, so others do not plan detours around it.
                    let lh = *LC_HOLD;
                    let hold = if lh > 0 && r.is_finite() { ((r as i64) + lh).min(horizon + 2) } else { horizon + 2 };
                    intents[b] = Intent::Go { goals: vec![pb], hold, rank: 0 };
                } else if r - dd * *STAGE_F > self.cfg.stage_margin {
                    // Truck still away: wait at a staging cell off the corridor.
                    let goals = if st.staging_mask[tr][pb as usize] { vec![pb] } else { st.staging[tr].clone() };
                    intents[b] = Intent::Go { goals, hold: horizon + 2, rank: 3 };
                } else {
                    let mut cells = st.load_cells[tr].clone();
                    if r > tune_f("LC_NOEXIT", 1e9) {
                        // Truck not here yet: wait on load cells that are not aisle exits, so the
                        // aisle below stays open (exits are still used once the truck is close).
                        let w = st.w as u16;
                        let dead: Vec<u16> = cells.iter().copied().filter(|&c| {
                            let s = c as usize + w as usize;
                            s >= st.n || !st.walk[s]
                        }).collect();
                        if !dead.is_empty() {
                            cells = dead;
                        }
                    }
                    cells.sort();
                    let hold = f64::max(2.0, r - dd + 2.0).min(*APPROACH_HOLD); // APPROACH_HOLD: cap the free-goal window
                    intents[b] = Intent::Go { goals: cells, hold: if hold.is_finite() { hold as i64 } else { 2 }, rank: if r == 0.0 { 0 } else { 2 } };
                }
                continue;
            }
            let st = self.store.as_ref().unwrap();
            // SPEC: an idle bot with room picks a speculative item: a type stored far from the
            // trucks that few bots hold loose. When an order wants it, it is already on the floor.
            let spec_max = tune_i("SPEC", 0) as usize;
            if spec_max > 0 && p.inv_list[b].len() < spec_max {
                let copies = tune_i("SPEC_COPIES", 2) as i32;
                let mut loose_n = [0i32; NT];
                for &(bb, idx, ty) in &loose {
                    if !used.contains(&(bb, idx)) {
                        loose_n[ty as usize] += 1;
                    }
                }
                let mut best: Option<(f64, usize, u16)> = None;
                for ty in 0..st.items_by_type.len().min(NT) {
                    if loose_n[ty] >= copies {
                        continue;
                    }
                    for &item in &st.items_by_type[ty] {
                        for &cell in &st.access[item] {
                            let far: f64 = (0..ntr).map(|t| st.d_load(cell, t).0).sum::<f64>() / ntr as f64;
                            let v = far - tune_f("SPEC_GO", 0.7) * st.d(pb, cell);
                            if best.map(|x| v > x.0).unwrap_or(true) {
                                best = Some((v, item, cell));
                            }
                        }
                    }
                }
                if let Some((v, item, cell)) = best {
                    if v > tune_f("SPEC_MIN", 0.0) {
                        if pb == cell {
                            intents[b] = Intent::Act(Action::Pick(item));
                        } else {
                            intents[b] = Intent::Go { goals: vec![cell], hold: 2, rank: 3 };
                        }
                        continue;
                    }
                }
            }
            if tune_i("CIRCULATE", 0) == 1 && !st.circ.is_empty() {
                // Idle: keep circulating through the one-way aisle segments (never park).
                if self.last_seg.len() != nb {
                    self.last_seg = vec![-1; nb];
                }
                let sg = st.seg_of[pb as usize];
                let goal = if sg >= 0 && st.circ[sg as usize].1 != pb {
                    self.last_seg[b] = sg;
                    st.circ[sg as usize].1
                } else {
                    if sg >= 0 {
                        self.last_seg[b] = sg;
                    }
                    let last = self.last_seg[b];
                    (0..st.circ.len()).filter(|&k| k as i16 != last && st.circ[k].0 != pb)
                        .min_by(|&a, &c| st.d(pb, st.circ[a].0).partial_cmp(&st.d(pb, st.circ[c].0)).unwrap())
                        .map(|k| st.circ[k].0).unwrap_or(pb)
                };
                intents[b] = Intent::Go { goals: vec![goal], hold: 1, rank: 4 };
                continue;
            }
            if let Some(tt) = stocker_of(b) {
                // Stocker: hold the 3 types stored farthest from truck tt; refill, then wait at tt's staging cells.
                if tt < st.load_cells.len() {
                    let mut far: Vec<(f64, usize)> = (0..st.items_by_type.len().min(NT)).filter(|&ty| !st.items_by_type[ty].is_empty()).map(|ty| {
                        let d = st.items_by_type[ty].iter().flat_map(|&i| st.access[i].iter()).map(|&c| st.d_load(c, tt).0).fold(INF, f64::min);
                        (d, ty)
                    }).collect();
                    far.sort_by(|a, c| c.0.partial_cmp(&a.0).unwrap());
                    let want: Vec<usize> = far.iter().take(3).map(|x| x.1).collect();
                    let missing: Vec<usize> = want.iter().copied().filter(|&ty| !p.inv_list[b].iter().any(|&h| h as usize == ty)).collect();
                    if !missing.is_empty() && p.inv_list[b].len() < CAPACITY as usize {
                        let ty = missing[0];
                        if let Some(&it) = st.items_by_type[ty].iter().find(|&&i| st.access[i].contains(&pb)) {
                            intents[b] = Intent::Act(Action::Pick(it));
                        } else {
                            let mut g: Vec<u16> = st.items_by_type[ty].iter().flat_map(|&i| st.access[i].iter().copied()).collect();
                            g.sort();
                            g.dedup();
                            intents[b] = Intent::Go { goals: g, hold: 2, rank: 3 };
                        }
                    } else {
                        let goals = if st.staging_mask[tt][pb as usize] { vec![pb] } else { st.staging[tt].clone() };
                        intents[b] = Intent::Go { goals, hold: horizon + 2, rank: 4 };
                    }
                    continue;
                }
            }
            let goals = if self.cfg.zone_park && !st.zone_goals.is_empty() {
                // Idle: wait at the end of this bot's own aisle (at least one bot per aisle).
                let z = &st.zone_goals[b % st.zone_goals.len()];
                if z.contains(&pb) { vec![pb] } else { z.clone() }
            } else {
                self.park_goals(pb, self.cfg.central_park)
            };
            intents[b] = Intent::Go { goals, hold: horizon + 2, rank: 4 };
        }

        // PARK_SPREAD=B: spread idle bots over B vertical bands of the store (the westbound row drifts empty bots
        // west). An idle bot in a band holding more than its share moves to the central parking cells of the
        // nearest band below its share.
        let bands = tune_i("PARK_SPREAD", 0) as i32;
        if bands > 1 {
            let st = self.store.as_ref().unwrap();
            let w = st.w;
            let band = |c: u16| ((c as i32 % w) * bands / w).min(bands - 1);
            let idle: Vec<usize> = (0..nb).filter(|&b| matches!(&intents[b], Intent::Go { rank: 4, hold, .. } if *hold == horizon + 2)).collect();
            if !idle.is_empty() {
                let share = (idle.len() as i32 + bands - 1) / bands;
                let mut cnt = vec![0i32; bands as usize];
                for &b in &idle {
                    cnt[band(p.pos[b]) as usize] += 1;
                }
                let mut order = idle.clone();
                order.sort_by_key(|&b| p.pos[b] as i32 % w);
                for &b in &order {
                    let my = band(p.pos[b]) as usize;
                    if cnt[my] <= share {
                        continue;
                    }
                    let target = (0..bands as usize).filter(|&k| cnt[k] < share).min_by_key(|&k| (k as i32 - my as i32).abs());
                    if let Some(k) = target {
                        let goals: Vec<u16> = st.central_park.iter().copied().filter(|&c| band(c) as usize == k).collect();
                        let goals = if goals.is_empty() { st.parking.iter().copied().filter(|&c| band(c) as usize == k).collect::<Vec<u16>>() } else { goals };
                        if !goals.is_empty() {
                            cnt[my] -= 1;
                            cnt[k] += 1;
                            intents[b] = Intent::Go { goals, hold: horizon + 2, rank: 4 };
                        }
                    }
                }
            }
        }
        if tune_i("TOUR_DEBUG", 0) < 0 && self.tour_dock.iter().any(|&d| d == 30) {
            let st = self.store.as_ref().unwrap();
            let desc: Vec<String> = (0..nb).filter(|&b| held[b][..ntr].iter().any(|&n| n > 0)).map(|b| match &intents[b] {
                Intent::Act(_) => format!("{}:act", b),
                Intent::Go { goals, hold, rank } => format!("{}:go{:?} h{} r{} at{:?}", b, goals.iter().map(|&g| st.xy(g)).collect::<Vec<_>>(), hold, rank, st.xy(p.pos[b])),
            }).collect();
            log(&format!("INTENTS R{} {:?}", p.round, desc));
        }
        // RETIRE: bots with id index >= ACTIVE that stand on the spawn tile (collision-exempt) stay there.
        if tune_i("RETIRE", 0) == 1 {
            let st = self.store.as_ref().unwrap();
            let active = tune_i("ACTIVE", 999) as usize;
            for b in 0..nb {
                if b >= active && Some(p.pos[b]) == st.spawn && p.inv_list[b].is_empty() {
                    intents[b] = Intent::Act(Action::Wait);
                }
            }
        }
        // HEADON: two bots facing each other on the bay row (each one's next step toward its goal is
        // toward the other): the more urgent one goes first, the other dodges off the row on its own
        // side for a few rounds.
        let mut winners: Vec<usize> = vec![];
        if tune_i("HEADON", 0) == 1 {
            if self.dodge.len() != nb {
                self.dodge = vec![None; nb];
            }
            let st = self.store.as_ref().unwrap();
            let w = st.w;
            let mut dir = vec![0i32; nb];
            for b in 0..nb {
                let pb = p.pos[b];
                if !st.load_row[pb as usize] {
                    continue;
                }
                let Intent::Go { goals, .. } = &intents[b] else { continue };
                if goals.contains(&pb) {
                    continue;
                }
                let dm = st.dist_to_set(goals);
                let Some(d0) = hget(&dm, pb) else { continue };
                for &nc in &st.nbrs[pb as usize] {
                    if st.load_row[nc as usize] && hget(&dm, nc).map(|d| d < d0).unwrap_or(false) {
                        dir[b] = (nc as i32 % w) - (pb as i32 % w);
                    }
                }
            }
            let urgency = |b: usize, s: &Brain| -> f64 {
                let r = match &intents[b] { Intent::Go { rank, .. } => *rank as f64, _ => -1.0 };
                r - s.stuck[b].min(12) as f64 / 3.0 + b as f64 * 1e-3
            };
            for a in 0..nb {
                for b in 0..nb {
                    if dir[a] != 1 || dir[b] != -1 {
                        continue;
                    }
                    let (pa, pbb) = (p.pos[a] as i32, p.pos[b] as i32);
                    let gap = pbb - pa;
                    if pa / w != pbb / w || !(1..=2).contains(&gap) {
                        continue;
                    }
                    if gap == 2 && (0..nb).any(|o| p.pos[o] as i32 == pa + 1) {
                        continue;
                    }
                    let (win, lose) = if urgency(a, self) <= urgency(b, self) { (a, b) } else { (b, a) };
                    if self.dodge[lose].map(|d| d.1 > p.round).unwrap_or(false) {
                        winners.push(win);
                        continue;
                    }
                    // Dodge cell: nearest off-row cell reachable without passing the winner.
                    let wx = p.pos[win] as i32 % w;
                    let lx = p.pos[lose] as i32 % w;
                    let mut seen = std::collections::HashSet::new();
                    let mut q = VecDeque::new();
                    q.push_back((p.pos[lose], 0));
                    seen.insert(p.pos[lose]);
                    let mut found = None;
                    while let Some((c, d)) = q.pop_front() {
                        if !st.load_row[c as usize] && (0..nb).all(|o| p.pos[o] != c) {
                            found = Some(c);
                            break;
                        }
                        if d >= 8 {
                            continue;
                        }
                        for &nc in &st.nbrs[c as usize] {
                            let nx = nc as i32 % w;
                            let wrong_side = if wx > lx { nx >= wx } else { nx <= wx };
                            if nc == p.pos[win] || (st.load_row[nc as usize] && wrong_side) || !seen.insert(nc) {
                                continue;
                            }
                            q.push_back((nc, d + 1));
                        }
                    }
                    if let Some(c) = found {
                        self.dodge[lose] = Some((c, p.round + tune_i("DODGE_ROUNDS", 4)));
                        winners.push(win);
                    }
                }
            }
            for b in 0..nb {
                if let Some((c, until)) = self.dodge[b] {
                    if until <= p.round {
                        self.dodge[b] = None;
                    } else if matches!(intents[b], Intent::Go { .. }) {
                        intents[b] = Intent::Go { goals: vec![c], hold: 2, rank: 3 };
                    }
                }
            }
        }
        // OPP_SPEC=c: a moving bot with spare room (inventory + planned picks < capacity) that stands next to a
        // shelf picks one item there if fewer than c of that type are held fleet-wide (stock for orders not yet
        // shown; with few item types it is likely needed soon). Costs one round.
        let opp = tune_i("OPP_SPEC", 0) as i32;
        if opp > 0 {
            let st = self.store.as_ref().unwrap();
            let mut held_n = [0i32; NT];
            for b in 0..nb {
                for &ty in &p.inv_list[b] {
                    held_n[ty as usize] += 1;
                }
                for s in self.routes.get(b).map(|r| r.as_slice()).unwrap_or(&[]) {
                    if let Stop::P { typ, .. } = s {
                        held_n[*typ as usize] += 1;
                    }
                }
            }
            for b in 0..nb {
                if !matches!(intents[b], Intent::Go { .. }) {
                    continue;
                }
                let planned = self.routes.get(b).map(|r| r.iter().filter(|s| matches!(s, Stop::P { .. })).count()).unwrap_or(0);
                if p.inv_list[b].len() + planned >= CAPACITY as usize {
                    continue;
                }
                let pb = p.pos[b];
                let mut best: Option<(i32, usize, u8)> = None;
                for ty in 0..st.items_by_type.len().min(NT) {
                    if held_n[ty] >= opp {
                        continue;
                    }
                    if let Some(&it) = st.items_by_type[ty].iter().find(|&&i| st.access[i].contains(&pb)) {
                        if best.map(|x| held_n[ty] < x.0).unwrap_or(true) {
                            best = Some((held_n[ty], it, ty as u8));
                        }
                    }
                }
                if let Some((_, it, ty)) = best {
                    intents[b] = Intent::Act(Action::Pick(it));
                    held_n[ty as usize] += 1;
                }
            }
        }
        // UPPER_CAP: admission control for the upper block (bay row + upper aisles, rows 1..cross-1).
        // A bot about to enter it from the cross row waits while the block already holds UPPER_CAP bots;
        // carriers (lowest rank, then nearest) are admitted first.
        let cap = tune_i("UPPER_CAP", 0) as usize;
        if cap > 0 {
            let st = self.store.as_ref().unwrap();
            let w = st.w;
            let cross_y = 9;
            let ys: Vec<i32> = p.pos.iter().map(|&c| c as i32 / w).collect();
            let mut inside = ys.iter().filter(|&&y| y >= 1 && y < cross_y).count();
            let mut cand: Vec<(i32, usize, usize)> = vec![];
            for b in 0..nb {
                if ys[b] != cross_y {
                    continue;
                }
                let Intent::Go { goals, rank, .. } = &intents[b] else { continue };
                if goals.is_empty() || !goals.iter().all(|&g| (g as i32 / w) < cross_y) {
                    continue;
                }
                let carry = if p.inv_list[b].is_empty() { 1 } else { 0 };
                cand.push((*rank * 2 + carry, b, b));
            }
            cand.sort();
            for &(_, b, _) in &cand {
                if inside < cap {
                    inside += 1;
                } else {
                    intents[b] = Intent::Go { goals: vec![p.pos[b]], hold: 2, rank: 3 };
                }
            }
        }
        // 4. Prioritized planning: acting bots, then stuck bots, then by role. A bot that cannot
        // get out of a higher-priority bot's way jumps to the front and planning restarts.
        let movers: Vec<usize> = (0..nb).filter(|&b| matches!(intents[b], Intent::Go { .. })).collect();
        for &b in &movers {
            if let Intent::Go { rank, .. } = intents[b] {
                if rank <= 1 {
                    self.starve[b] += 1;
                }
            }
        }
        let mut keyed: Vec<(f64, f64, usize)> = movers.iter().map(|&b| {
            let Intent::Go { goals, rank, .. } = &intents[b] else { unreachable!() };
            let jitter = if self.stuck[b] > 3 { self.rng.random() * tune_f("JITTER", 3.0) } else { 0.0 };
            let togo = if *rank <= 1 {
                hget(&self.store.as_ref().unwrap().dist_to_set(goals), p.pos[b]).unwrap_or(INF)
            } else {
                0.0
            };
            let mut boost = if winners.contains(&b) { 10.0 } else { 0.0 };
            // CARRY_PRIO: carriers plan before empty bots, so detours fall on bots without cargo.
            if !p.inv_list[b].is_empty() {
                boost += tune_f("CARRY_PRIO", 0.0);
            }
            (*rank as f64 - (self.stuck[b].min(12) as f64) / 3.0 - self.starve[b] as f64 / 4.0 + jitter - boost, togo, b)
        }).collect();
        // SPAWN_FIRST: bots on or near the spawn tile are planned first, in ID order, so the stacked start
        // streams out of both exits every round (a higher ID can follow into the cell a lower ID just left).
        if *SPAWN_FIRST > 0 {
            let st = self.store.as_ref().unwrap();
            if let Some(sp) = st.spawn {
                for k in keyed.iter_mut() {
                    let b = k.2;
                    if st.d(p.pos[b], sp) <= *SPAWN_FIRST as f64 {
                        k.0 = -1000.0 + b as f64 * 0.01;
                        k.1 = 0.0;
                    }
                }
            }
        }
        keyed.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap().then(a.1.partial_cmp(&b.1).unwrap()).then(a.2.cmp(&b.2)));
        let mut order: Vec<usize> = keyed.iter().map(|k| k.2).collect();
        if tune_i("PIBT", 0) == 1 {
            return self.pibt_moves(p, &intents);
        }
        let mut acts = vec![];
        for _ in 0..4 {
            let (a, failed) = self.plan_moves(p, &intents, &order, t0);
            acts = a;
            match failed {
                Some(f) if t0.elapsed().as_secs_f64() <= self.cfg.round_budget / 2.0 => {
                    order.retain(|&x| x != f);
                    order.insert(0, f);
                }
                _ => break,
            }
        }
        // Randomized priority orders (Bennewitz, Burgard & Thrun, RAS 2002): try perturbed
        // orders and keep the joint plan with the lowest weighted arrival estimate.
        let mut best_cost = self.plan_cost;
        let mut best_paths = self.cur_paths.clone();
        let tries = if nb >= self.cfg.pp_min_bots && !order.is_empty() { self.cfg.pp_tries } else { 0 };
        // STICKY: last round's chosen order (movers that are still moving, then new movers by key) is a
        // candidate that wins unless another order is better by more than STICKY_M (no priority flip-flops).
        let sticky_m = tune_f("STICKY", 0.0);
        if sticky_m > 0.0 && !order.is_empty() && !self.last_prio.is_empty() {
            let mut alt: Vec<usize> = self.last_prio.iter().copied().filter(|b| order.contains(b)).collect();
            for &b in &order {
                if !alt.contains(&b) {
                    alt.push(b);
                }
            }
            if alt != order {
                let base_cost = best_cost;
                let base_acts = acts.clone();
                let (a2, f2) = self.plan_moves(p, &intents, &alt, t0);
                if f2.is_none() && self.plan_cost <= base_cost + sticky_m {
                    best_cost = self.plan_cost - sticky_m;
                    acts = a2;
                    order = alt;
                    best_paths = self.cur_paths.clone();
                } else {
                    acts = base_acts;
                }
            } else {
                best_cost -= sticky_m;
            }
        }
        for _ in 0..tries {
            if t0.elapsed().as_secs_f64() > self.cfg.pp_budget {
                break;
            }
            let mut alt = order.clone();
            for _ in 0..std::cmp::max(1, alt.len() / 4) {
                let i = self.rng.randrange(alt.len());
                let j = (i as i64 - self.rng.randint(1, 3)).max(0) as usize;
                let x = alt.remove(i);
                alt.insert(j, x);
            }
            let (a2, f2) = self.plan_moves(p, &intents, &alt, t0);
            if f2.is_none() && self.plan_cost < best_cost {
                best_cost = self.plan_cost;
                acts = a2;
                order = alt;
                best_paths = self.cur_paths.clone();
            }
        }
        if tune_i("GOAL_LOG", 0) == 1 {
            // GOAL_LOG: one line per bot per round: rank and the first goal cell (flip-flop analysis).
            let mut line = format!("G {}", p.round);
            if p.round % 50 == 0 {
                use std::sync::atomic::Ordering::Relaxed;
                log(&format!("ASTAR found {} horizon {} maxexp {} (max_exp {}, horizon {})", ASTAR_STATS[0].load(Relaxed), ASTAR_STATS[1].load(Relaxed), ASTAR_STATS[2].load(Relaxed), self.cfg.max_exp, self.cfg.horizon));
            }
            for b in 0..nb {
                match &intents[b] {
                    Intent::Go { goals, rank, .. } => line += &format!(" {}:{}", rank, goals.first().copied().unwrap_or(0)),
                    _ => line += " a:0",
                }
            }
            log(&line);
        }
        if tune_i("BOT_DEBUG", -1) >= 0 {
            // BOT_DEBUG=b: log bot b's intent, goals and chosen path every round.
            let st = self.store.as_ref().unwrap();
            let b = tune_i("BOT_DEBUG", -1) as usize;
            if b < nb {
                let (goals, hold, rank) = match &intents[b] { Intent::Go { goals, hold, rank } => (goals.clone(), *hold, *rank), _ => (vec![], 0, -1) };
                let path: Vec<(i32, i32)> = best_paths.get(b).map(|v| v.iter().map(|&c| st.xy(c)).collect()).unwrap_or_default();
                let route: Vec<String> = self.routes.get(b).map(|r| r.iter().map(|s| match s { Stop::P { typ, tr, cell, .. } => format!("P{}t{}@{:?}", typ, tr, st.xy(*cell)), Stop::L { tr } => format!("L{}", tr) }).collect()).unwrap_or_default();
                if p.round >= tune_i("BOT_DEBUG_R0", 9999) as i64 && p.round <= tune_i("BOT_DEBUG_R1", -1) as i64 {
                    for o in 0..nb {
                        let r: Vec<String> = self.routes.get(o).map(|r| r.iter().map(|s| match s { Stop::P { typ, tr, .. } => format!("P{}t{}", typ, tr), Stop::L { tr } => format!("L{}", tr) }).collect()).unwrap_or_default();
                        log(&format!("  ALL R{} bot {} pos {:?} inv {:?} route {:?}", p.round, o, st.xy(p.pos[o]), p.inv_list[o], r));
                    }
                }
                log(&format!("BOT R{} pos {:?} inv {:?} rank {} hold {} goals {:?} route {:?} path {:?}", p.round, st.xy(p.pos[b]), p.inv_list[b],
                    rank, hold, goals.iter().take(6).map(|&c| st.xy(c)).collect::<Vec<_>>(), route, path.iter().take(8).collect::<Vec<_>>()));
            }
        }
        if tune_i("EAST_DEBUG", 0) == 1 {
            let st = self.store.as_ref().unwrap();
            for b in 0..nb {
                let pb = p.pos[b];
                if st.load_row[pb as usize] && matches!(&acts[b], Action::Move(m) if *m == "move_right") {
                    let (goals, hold, rank) = match &intents[b] { Intent::Go { goals, hold, rank } => (goals.clone(), *hold, *rank), _ => (vec![], 0, -1) };
                    let path: Vec<(i32, i32)> = best_paths.get(b).map(|v| v.iter().map(|&c| st.xy(c)).collect()).unwrap_or_default();
                    log(&format!("EASTW row_dir {} east_w {} west_w {}", st.row_dir, st.step_w(pb, pb + 1), st.step_w(pb, pb - 1)));
                    log(&format!("EAST R{} bot {} at {:?} inv {} goals {:?} hold {} rank {} path {:?}", p.round, b, st.xy(pb), p.inv_list[b].len(),
                        goals.iter().map(|&c| st.xy(c)).collect::<Vec<_>>(), hold, rank, path));
                }
            }
        }
        self.flow_paths = best_paths;
        self.last_prio = order.clone();
        if tune_i("PBS", 0) == 1 {
            let dl = self.cfg.pp_budget + tune_f("PBS_BUDGET", 0.25);
            if let Some((a3, c3)) = self.pbs_moves(p, &intents, t0, dl) {
                if tune_i("PBS_ALWAYS", 0) == 1 || c3 < best_cost {
                    acts = a3;
                }
            }
        }
        // SPAWN_RELEASE: stream the stacked start out of both spawn exits. For each exit cell: if its occupant
        // moves away this round, the lowest-ID waiting spawn bot with a task and a higher ID than the occupant
        // follows it in (ID-order moves make that legal); an empty exit nobody enters takes such a bot too.
        if *SPAWN_RELEASE {
            let st = self.store.as_ref().unwrap();
            if let Some(sp) = st.spawn {
                let dest = |b: usize, a: &Action| -> u16 {
                    if let Action::Move(m) = a {
                        let (x, y) = st.xy(p.pos[b]);
                        for (dx, dy, name) in MOVES {
                            if *m == name {
                                let (nx, ny) = (x + dx, y + dy);
                                return (ny * st.w + nx) as u16;
                            }
                        }
                    }
                    p.pos[b]
                };
                let exits: Vec<u16> = st.nbrs[sp as usize].clone();
                let mut used: Vec<usize> = vec![];
                for &e in &exits {
                    if (0..nb).any(|b| p.pos[b] != e && dest(b, &acts[b]) == e) {
                        continue; // someone already moves in
                    }
                    let occ = (0..nb).find(|&b| p.pos[b] == e);
                    let min_id = match occ {
                        Some(o) => {
                            if dest(o, &acts[o]) == e {
                                continue; // occupant stays
                            }
                            o + 1
                        }
                        None => 0,
                    };
                    let cand = (min_id..nb).find(|&b| p.pos[b] == sp && !used.contains(&b) && matches!(acts[b], Action::Wait)
                        && matches!(&intents[b], Intent::Go { rank, .. } if *rank <= 2));
                    if let Some(b) = cand {
                        acts[b] = self.move_to(sp, e);
                        used.push(b);
                    }
                }
            }
        }
        acts
    }

    fn pibt_moves(&mut self, p: &Parsed, intents: &[Intent]) -> Vec<Action> {
        let nb = p.pos.len();
        if self.pibt_age.len() != nb {
            self.pibt_age = vec![0.0; nb];
        }
        let mut acts = vec![Action::Wait; nb];
        let mut dist: Vec<Rc<Vec<u16>>> = vec![Rc::new(vec![]); nb];
        let mut prio = vec![f64::NEG_INFINITY; nb];
        let rank_w = tune_f("PIBT_RANK", 30.0);
        {
            let st = self.store.as_ref().unwrap();
            for b in 0..nb {
                match &intents[b] {
                    Intent::Act(a) => acts[b] = a.clone(),
                    Intent::Go { goals, rank, .. } => {
                        dist[b] = st.dist_to_set(goals);
                        if goals.contains(&p.pos[b]) {
                            self.pibt_age[b] = 0.0;
                        } else {
                            self.pibt_age[b] += 1.0;
                        }
                        prio[b] = self.pibt_age[b] + rank_w * (4 - (*rank).min(4)) as f64;
                    }
                }
            }
        }
        let tie: Vec<f64> = (0..nb).map(|_| self.rng.random()).collect();
        let next: Vec<u16> = {
            let st = self.store.as_ref().unwrap();
            let mut occ = vec![-1i32; st.n];
            for b in 0..nb {
                if Some(p.pos[b]) != st.spawn {
                    occ[p.pos[b] as usize] = b as i32;
                }
            }
            let mut ctx = Pibt { nbrs: &st.nbrs, pos: p.pos.clone(), occ, next: vec![None; nb], resv: vec![-1; st.n], dist, tie, spawn: st.spawn };
            for b in 0..nb {
                if ctx.dist[b].is_empty() {
                    let c = p.pos[b];
                    ctx.set(b, c);
                }
            }
            let mut order: Vec<usize> = (0..nb).filter(|&b| !ctx.dist[b].is_empty()).collect();
            order.sort_by(|&a, &b| prio[b].partial_cmp(&prio[a]).unwrap().then(a.cmp(&b)));
            for &b in &order {
                if ctx.next[b].is_none() {
                    ctx.run(b, None, 0);
                }
            }
            (0..nb).map(|b| ctx.next[b].unwrap_or(p.pos[b])).collect()
        };
        let mut paths = vec![vec![]; nb];
        for b in 0..nb {
            if let Intent::Go { .. } = intents[b] {
                acts[b] = if next[b] == p.pos[b] { Action::Wait } else { self.move_to(p.pos[b], next[b]) };
                paths[b] = vec![p.pos[b], next[b]];
            }
        }
        self.flow_paths = paths;
        acts
    }

    /// Truck visit order for carried items: cheapest overall (with CLOSE_W x delay at trucks
    /// whose orders the bot would close), then the order that serves early trucks first.
    fn route_order(&self, pos: u16, trucks: &[usize], ready: &[f64], closing: &[usize]) -> Vec<usize> {
        let st = self.store.as_ref().unwrap();
        let mut earliest = [0.0f64; MAXTR];
        for &tr in closing {
            let (dd, _) = st.d_load(pos, tr);
            earliest[tr] = f64::max(dd, ready[tr]) + 1.0;
        }
        let orders = if trucks.len() <= 3 { permutations(trucks) } else { vec![trucks.to_vec()] };
        let mut best = ((INF, INF, INF), orders[0].clone());
        for o in orders {
            let (mut tt, mut c, mut delay, mut arrivals) = (0.0, pos, 0.0, 0.0);
            for &tr in &o {
                let (dd, lc) = st.d_load(c, tr);
                let Some(lc) = lc else {
                    tt = INF;
                    break;
                };
                tt = f64::max(tt + dd, ready[tr]) + 1.0;
                c = lc;
                arrivals += tt;
                if closing.contains(&tr) {
                    delay += f64::max(0.0, tt - earliest[tr]);
                }
            }
            let score = (tt + self.cfg.close_w * delay, tt, arrivals);
            if score < best.0 {
                best = (score, o);
            }
        }
        best.1
    }
}

fn main() {
    let mut brain = Brain::new();
    let stdin = io::stdin();
    let mut out = io::stdout().lock();
    std::panic::set_hook(Box::new(|info| log(&format!("panic: {info}"))));
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let Ok(msg) = serde_json::from_str::<Value>(line) else {
            log("could not parse input line");
            continue;
        };
        match msg["type"].as_str() {
            Some("hello") => {
                writeln!(out, "{}", json!({"type": "ready", "protocol_version": 1})).ok();
                out.flush().ok();
            }
            Some("game_state") => {
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| brain.decide(&msg)));
                let actions = match r {
                    Ok(a) => a,
                    Err(_) => {
                        // Never die mid-game; all bots wait instead.
                        log(&format!("round {}: error, waiting", msg["round"]));
                        brain.plans.iter_mut().for_each(|p| p.clear());
                        brain.routes.iter_mut().for_each(|r| r.clear());
                        vec![]
                    }
                };
                writeln!(out, "{}", json!({"round": msg["round"], "actions": actions})).ok();
                out.flush().ok();
            }
            Some("game_over") | Some("game_end") => {
                log(&format!("{}: {}", msg["type"], msg));
                break;
            }
            _ => {}
        }
    }
}
