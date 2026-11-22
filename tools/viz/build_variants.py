"""Add replays of tested (not shipped) ideas to replays.json and rebuild replays.html.
Each variant: Nightmare seed 3 with the Rust bot and the variant's options."""
import json, os, subprocess, sys
src = open("/tmp/claude-0/-home-user-grocerybot/151103a2-3b2f-582e-afed-361653b2c138/scratchpad/viz/record2.py").read().split('if __name__ == "__main__":')[0]
exec(src)
D = "/tmp/claude-0/-home-user-grocerybot/151103a2-3b2f-582e-afed-361653b2c138/scratchpad/viz/"
BOT = ["/home/user/grocerybot/rust/target/release/grocerybot"]
VARIANTS = {
    "nm_aisle": {"GB_AISLE_W": "3", "GB_AISLE_DIR": "10"},
    "nm_spawn": {"GB_RETIRE": "1", "GB_ACTIVE": "14"},
    "nm_pbs": {"GB_PBS": "1", "GB_PBS_NODES": "2000", "GB_PBS_W": "8"},
    "nm_nocoll": {"GB_NORES": "1", "SIM_NOCOLL": "1"},
}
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
    print(key, out[key]["score"], file=sys.stderr)
json.dump(out, open(D + "replays.json", "w"), separators=(",", ":"))
commit = subprocess.run(["git", "-C", "/home/user/grocerybot", "rev-parse", "--short", "HEAD"], capture_output=True, text=True).stdout.strip()
t = open(D + "template.html").read().replace("__COMMIT__", "commit " + commit)
d = open(D + "replays.json").read()
open(D + "replays.html", "w").write(t.replace("__DATA__", d.replace("</", "<\\/")))
