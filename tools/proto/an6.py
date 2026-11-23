import json, sys
from collections import Counter
F=[json.loads(l) for l in open(sys.argv[1])]
res=[]
for r in range(31,len(F)-1):
  f=F[r]; g=F[r+1]
  for t in range(6):
    if f['t'][t][0]=='docked' and g['t'][t][0]=='leaving':
      # find bot that loaded at r at a load cell of truck t
      for i,(p,inv,a) in enumerate(f['b']):
        if a=='load' and p[1]==1:
          # find dock start
          d=r
          while d>0 and F[d-1]['t'][t][0]=='docked': d-=1
          # last pick time of this bot before r
          lp=None; loads_other=0; waits=0; moves=0
          for k in range(r-1,0,-1):
            pp,ii,aa=F[k]['b'][i]
            if aa.startswith('pick'): lp=k; break
          if lp is None: continue
          for k in range(lp+1,r):
            aa=F[k]['b'][i][2]
            if aa=='load': loads_other+=1
            elif aa=='wait': waits+=1
            else: moves+=1
          res.append((r-d, r-lp, d-lp, loads_other, waits, moves))
          break
n=len(res)
print(sys.argv[1], 'n',n, 'stay %.1f  pick->load %.1f  pick->dock %.1f  other loads %.2f waits %.1f moves %.1f' % tuple(sum(x[k] for x in res)/n for k in range(6)))
sys.path.insert(0,'/home/user/grocerybot/tools'); import sim
from collections import deque
L=sim.load_layout('nightmare'); gg=L['grid']; W,H=gg['width'],gg['height']
blocked={tuple(w) for w in gg['walls']}|{tuple(i['position']) for i in L['items']}
def bfs(srcs):
  d={s:0 for s in srcs}; q=deque(srcs)
  while q:
    x,y=q.popleft()
    for dx,dy in ((1,0),(-1,0),(0,1),(0,-1)):
      nn=(x+dx,y+dy)
      if 0<=nn[0]<W and 0<=nn[1]<H and nn not in blocked and nn not in d: d[nn]=d[(x,y)]+1; q.append(nn)
  return d
DT=[bfs([tuple(c) for c in t['load_cells']]) for t in L['trucks']]
ds=[]
for r in range(31,len(F)-1):
  f=F[r]; g=F[r+1]
  for t in range(6):
    if f['t'][t][0]=='docked' and g['t'][t][0]=='leaving':
      for i,(p,inv,a) in enumerate(f['b']):
        if a=='load' and p[1]==1:
          for k in range(r-1,0,-1):
            pp,ii,aa=F[k]['b'][i]
            if aa.startswith('pick'):
              ds.append((DT[t][tuple(pp)], r-k)); break
          break
print(' last pick cell -> truck BFS %.1f, actual rounds %.1f' % (sum(x[0] for x in ds)/len(ds), sum(x[1] for x in ds)/len(ds)))
