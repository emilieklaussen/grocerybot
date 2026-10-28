import json, sys, time, glob
sys.path.insert(0, "/home/user/my-bot")
import bot
for f in sys.argv[1:]:
    rows = [json.loads(l) for l in open(f)]
    b = bot.Brain(); ts = []
    for s in rows:
        t = time.perf_counter(); b.decide(s); ts.append(time.perf_counter() - t)
    ts.sort()
    print(f.split("/")[-1], "total %.1fs  mean %.3f  p99 %.3f  max %.3f" % (sum(ts), sum(ts)/len(ts), ts[int(len(ts)*.99)], ts[-1]))
