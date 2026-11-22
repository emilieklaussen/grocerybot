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
    if "GB_AISLE_DIR" in env:
        out[key]["dirs"] = aisle_dirs("nightmare")
    print(key, out[key]["score"], file=sys.stderr)
json.dump(out, open(D + "replays.json", "w"), separators=(",", ":"))
commit = subprocess.run(["git", "-C", "/home/user/grocerybot", "rev-parse", "--short", "HEAD"], capture_output=True, text=True).stdout.strip()
t = open(D + "template.html").read().replace("__COMMIT__", "commit " + commit)
d = open(D + "replays.json").read()
open(D + "replays.html", "w").write(t.replace("__DATA__", d.replace("</", "<\\/")))
