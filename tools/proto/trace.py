"""Run a bot on one seed and dump per-round compact state: python3 trace.py BOT SEED OUT [latency]"""
import json, subprocess, sys, time
sys.path.insert(0, "/home/user/grocerybot/tools")
import sim
bot, seed, out = sys.argv[1], int(sys.argv[2]), sys.argv[3]
lat = float(sys.argv[4]) if len(sys.argv) > 4 else 0.0
cmd = [sys.executable, "-u", bot] if bot.endswith(".py") else [bot]
eng = sim.Engine(sim.load_layout("nightmare"), seed=seed)
proc = subprocess.Popen(cmd, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True, bufsize=1)
proc.stdin.write(json.dumps({"type": "hello", "protocol_version": 1}) + "\n"); proc.stdin.flush(); proc.stdout.readline()
f = open(out, "w")
while not eng.done():
    obs = eng.observation(); obs["action_status"] = "ok"
    proc.stdin.write(json.dumps(obs) + "\n"); proc.stdin.flush()
    rep = json.loads(proc.stdout.readline())
    acts = {a["bot"]: a["action"] for a in rep["actions"]}
    f.write(json.dumps({"r": obs["round"], "s": obs["score"],
        "b": [[b["position"], b["inventory"], acts.get(b["id"], "-")] for b in obs["bots"]],
        "t": [[t["state"], t["rounds_until_back"], (t["order"] or {}).get("items_required"), (t["order"] or {}).get("items_delivered")] for t in obs["trucks"]]}) + "\n")
    eng.step(rep["actions"])
    if lat: time.sleep(lat)
proc.stdin.write(json.dumps({"type": "game_over"}) + "\n"); proc.stdin.close(); proc.wait()
print("score", eng.s["score"])
