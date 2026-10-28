"""Wraps bot.py: forwards messages, appends every game_state to $REC_DIR/<store-size>.jsonl."""
import json, os, subprocess, sys
bot = subprocess.Popen([sys.executable, "-u", sys.argv[1]], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
out = None
for line in sys.stdin:
    m = json.loads(line)
    if m.get("type") == "game_state" and out is None:
        g = m["grid"]; out = open(os.path.join(os.environ["REC_DIR"], f"{g['width']}x{g['height']}_{os.getpid()}.jsonl"), "w")
    if out and m.get("type") == "game_state":
        out.write(line)
    bot.stdin.write(line); bot.stdin.flush()
    if m.get("type") in ("hello", "game_state"):
        sys.stdout.write(bot.stdout.readline()); sys.stdout.flush()
bot.stdin.close()
