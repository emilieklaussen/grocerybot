"""Add replays of tested (not shipped) ideas to replays.json and rebuild replays.html.
Each variant: Nightmare seed 3 with the Rust bot and the variant's options."""
import json, os, subprocess, sys
src = open("/tmp/claude-0/-home-user-grocerybot/151103a2-3b2f-582e-afed-361653b2c138/scratchpad/viz/record2.py").read().split('if __name__ == "__main__":')[0]
exec(src)
D = "/tmp/claude-0/-home-user-grocerybot/151103a2-3b2f-582e-afed-361653b2c138/scratchpad/viz/"
BOT = [os.environ.get("VBOT", "/home/user/grocerybot/rust/target/release/grocerybot")]
VARIANTS = {
    "nm_aisle": {"GB_AISLE_W": "3", "GB_AISLE_DIR": "10", "GB_CIRCULATE": "1"},
    "nm_spawn": {"GB_RETIRE": "1", "GB_ACTIVE": "14"},
    "nm_pbs": {"GB_PBS": "1", "GB_PBS_NODES": "2000", "GB_PBS_W": "8"},
    "nm_nocoll": {"GB_NORES": "1", "SIM_NOCOLL": "1"},
    "nm_loop": {"GB_LOOP": "1", "GB_LOOP_GROUP": "2", "GB_LOOP_RELEASE": "5", "GB_LOOP_GAP": "8", "GB_LOOP_DISPERSE": "1", "GB_LOOP_NEXT": "1"},
}
def aisle_dirs(store):
    """Same rule as the bot (AISLE_DIR): 1-wide aisles alternate down/up, wider ones down-left / up-right."""
    lay = load_layout(store); g = lay["grid"]; W, H = g["width"], g["height"]
    walls = {tuple(w) for w in g["walls"]}; shelves = {tuple(i["position"]) for i in lay["items"]}
    walk = lambda x, y: (x, y) not in walls and (x, y) not in shelves
    rows = sorted({y for _, y in shelves})
    y0 = rows[0]; groups = []; x = 0
    while x < W:
        if walk(x, y0):
            s = x
            while x < W and walk(x, y0): x += 1
            groups.append((s, x - 1))
        else:
            x += 1
    col = {}; single = 0
    for a, b2 in groups:
        if a == b2:
            col[a] = 1 if single % 2 == 0 else -1; single += 1
        else:
            col[a] = 1; col[b2] = -1
    return [[x, y, d] for x, d in col.items() for y in rows if walk(x, y)]
def loop_arrows(store, split=False, group=0):
    """The bot's LOOP serpentine: up lane 0 to the bay row, east, down the next lane, east on the
    bottom row, up ..., down the last lane, west along the very bottom row. Returns [x, y, dx, dy]."""
    lay = load_layout(store); g = lay["grid"]; W, H = g["width"], g["height"]
    walls = {tuple(w) for w in g["walls"]}; shelves = {tuple(i["position"]) for i in lay["items"]}
    walk = lambda x, y: (x, y) not in walls and (x, y) not in shelves
    rows = sorted({y for _, y in shelves})
    all_lanes = sorted({x for x in range(W) for y in rows if walk(x, y)})
    k = len(all_lanes) // 2
    if k % 2: k -= 1
    groups = [all_lanes[:k], all_lanes[k:]] if split else [all_lanes]
    if group >= 2:
        groups = [all_lanes[i:i + group] for i in range(0, len(all_lanes), group)]
        if len(groups[-1]) < 2:
            groups[-2] += groups.pop()
    ytop = min(c[1] for t in lay["trucks"] for c in t["load_cells"]); yb, yret = H - 3, H - 2
    res = []
    for lanes in groups:
        res += one_loop(lanes[: len(lanes) & ~1], ytop, yb, yret)
    return res

def one_loop(lanes, ytop, yb, yret):
    seq = []
    def push(c):
        if not seq or seq[-1] != c: seq.append(c)
    x0 = lanes[0]
    for y in range(yret, ytop - 1, -1): push((x0, y))
    for i in range(len(lanes) - 1):
        xa, xb = lanes[i], lanes[i + 1]; last = i + 1 == len(lanes) - 1
        if i % 2 == 0:
            for x in range(xa, xb + 1): push((x, ytop))
            for y in range(ytop, (yret if last else yb) + 1): push((xb, y))
        else:
            for x in range(xa, xb + 1): push((x, yb))
            for y in range(yb, ytop - 1, -1): push((xb, y))
    for x in range(lanes[-1] - 1, x0 - 1, -1): push((x, yret))
    if seq[-1] == (x0, yret): seq.pop()
    return [[x, y, seq[(i + 1) % len(seq)][0] - x, seq[(i + 1) % len(seq)][1] - y] for i, (x, y) in enumerate(seq)]
out = json.load(open(D + "replays.json"))
for key, env in VARIANTS.items():
    if len(sys.argv) > 1 and key not in sys.argv[1:]:
        continue
    saved = dict(os.environ)
    os.environ.update(env)  # SIM_NOCOLL is read by the in-process engine
    try:
        out[key] = record("nightmare", 3, BOT, env)
    finally:
        os.environ.clear(); os.environ.update(saved)
    if "GB_LOOP" in env:
        out[key]["arrows"] = loop_arrows("nightmare", env.get("GB_LOOP_SPLIT") == "1", int(env.get("GB_LOOP_GROUP", "0")))
    if "GB_AISLE_DIR" in env:
        out[key]["dirs"] = aisle_dirs("nightmare")
    print(key, out[key]["score"], file=sys.stderr)
json.dump(out, open(D + "replays.json", "w"), separators=(",", ":"))
commit = subprocess.run(["git", "-C", "/home/user/grocerybot", "rev-parse", "--short", "HEAD"], capture_output=True, text=True).stdout.strip()
t = open(D + "template.html").read().replace("__COMMIT__", "commit " + commit)
d = open(D + "replays.json").read()
open(D + "replays.html", "w").write(t.replace("__DATA__", d.replace("</", "<\\/")))
