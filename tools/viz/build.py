"""Record one game per store with the current game bot (play.py) and rebuild replays.html."""
import json, subprocess, sys
src = open("/tmp/claude-0/-home-user-grocerybot/151103a2-3b2f-582e-afed-361653b2c138/scratchpad/viz/record2.py").read().split('if __name__ == "__main__":')[0]
exec(src)
D = "/tmp/claude-0/-home-user-grocerybot/151103a2-3b2f-582e-afed-361653b2c138/scratchpad/viz/"
out = {}
for store in ["easy", "medium", "hard", "expert", "nightmare"]:
    out[store] = record(store, 3, ["python3", "-u", "/home/user/grocerybot/play.py"])
    print(store, out[store]["score"], file=sys.stderr)
json.dump(out, open(D + "replays.json", "w"), separators=(",", ":"))
commit = subprocess.run(["git", "-C", "/home/user/grocerybot", "rev-parse", "--short", "HEAD"], capture_output=True, text=True).stdout.strip()
t = open(D + "template.html").read().replace("__COMMIT__", "commit " + commit)
d = open(D + "replays.json").read()
open(D + "replays.html", "w").write(t.replace("__DATA__", d.replace("</", "<\\/")))
