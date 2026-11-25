"""Successive-halving random search over Nightmare options (simulator, paired seeds).

Stage 1: N random configs on seeds 501-508; stage 2: top K on 509-524; stage 3: top 2 on 525-540.
Results append to search.log as JSON lines. Baseline score files per seed come from results/.
"""
import json, os, random, subprocess, sys

D = os.path.dirname(os.path.abspath(__file__))
BOT = os.path.join(D, sys.argv[1] if len(sys.argv) > 1 else "gb_ls")
N = int(os.environ.get("S_N", "40"))
K = int(os.environ.get("S_K", "6"))
LOG = os.path.join(D, "search.log")
SPACE = {
    "LATE_SQ": [0, 0.1, 0.2, 0.5],
    "LOAD_W": [0, 1, 3, 5],
    "RANK_W0": [4, 8, 12],
    "BACK_PEN": [1.5, 3, 4],
    "EMPTY_ROW": [0, 2, 3],
    "MARGIN": [1, 2, 3],
    "TRAFFIC_C": [0.7, 1.0, 1.3],
    "CORRIDOR_PICK": [0, 2],
    "LC_HOLD": [0, 1],
    "NEAREST": [6, 10],
    "Q_W": [0, 0.3],
    "STAGE_NEAR": [0, 1],
    "STAGE_F": [1, 1.5],
}


def run(cfg, seeds):
    env = dict(os.environ)
    for k, v in cfg.items():
        env["GB_" + k] = str(v)
    out = subprocess.run([sys.executable, "tools/sim.py", "run", "--store", "nightmare", "--seeds", seeds, "--jobs", "4",
                          "--latency", "0.17", "--bot", BOT, "--json"], cwd="/home/user/grocerybot", env=env,
                         capture_output=True, text=True).stdout
    res = {}
    for line in out.splitlines():
        try:
            r = json.loads(line)
            res[r["seed"]] = r["score"]
        except Exception:
            pass
    return res


def base_scores():
    b = {}
    for f in ["results/nm16_HZFIX1.jsonl", "results/nm_hz1_517.jsonl"]:
        for line in open("/home/user/grocerybot/" + f):
            r = json.loads(line)
            b[r["seed"]] = r["score"]
    return b


def log(obj):
    with open(LOG, "a") as f:
        f.write(json.dumps(obj) + "\n")


def diff(res, base):
    d = [res[s] - base[s] for s in res if s in base]
    return sum(d) / len(d) if d else None


if __name__ == "__main__":
    rng = random.Random(int(os.environ.get("S_SEED", "7")))
    base = base_scores()
    cfgs = []
    seen = set()
    while len(cfgs) < N:
        c = {k: rng.choice(v) for k, v in SPACE.items()}
        key = json.dumps(c, sort_keys=True)
        if key not in seen:
            seen.add(key)
            cfgs.append(c)
    stage1 = []
    for c in cfgs:
        r = run(c, "501-508")
        d = diff(r, base)
        stage1.append((d, c, r))
        log({"stage": 1, "cfg": c, "diff": d, "scores": r})
    stage1.sort(key=lambda x: -x[0])
    stage2 = []
    for d1, c, r1 in stage1[:K]:
        r2 = run(c, "509-524")
        allr = {**r1, **r2}
        d = diff(allr, base)
        stage2.append((d, c, allr))
        log({"stage": 2, "cfg": c, "diff": d, "scores": allr})
    stage2.sort(key=lambda x: -x[0])
    for d2, c, r2 in stage2[:2]:
        r3 = run(c, "525-532")
        allr = {**r2, **r3}
        log({"stage": 3, "cfg": c, "diff": diff(allr, base), "n": len(allr), "scores": allr})
