import json, sys
from collections import Counter, deque
sys.path.insert(0,'/home/user/grocerybot/tools'); import sim
L=sim.load_layout('nightmare'); g=L['grid']; W,H=g['width'],g['height']
blocked={tuple(w) for w in g['walls']}|{tuple(i['position']) for i in L['items']}
cache={}
def bfs(s):
  if s in cache: return cache[s]
  d={s:0}; q=deque([s])
  while q:
    x,y=q.popleft()
    for dx,dy in ((1,0),(-1,0),(0,1),(0,-1)):
      n=(x+dx,y+dy)
      if 0<=n[0]<W and 0<=n[1]<H and n not in blocked and n not in d: d[n]=d[(x,y)]+1; q.append(n)
  cache[s]=d; return d
F=[json.loads(l) for l in open(sys.argv[1])]
nb=len(F[0]['b'])
tot_mv=0; tot_bfs=0; tot_wait=0; legs=0; held_legs=Counter()
for i in range(nb):
  start=None; mv=0; wt=0
  for r,f in enumerate(F):
    p,inv,a=f['b'][i]
    p=tuple(p)
    if a.startswith('pick') or a=='load':
      if start is not None:
        bd=bfs(start).get(p,0)
        key='held' if inv else 'empty'
        held_legs[key+'_mv']+=mv; held_legs[key+'_bfs']+=bd; held_legs[key+'_wait']+=wt; held_legs[key+'_n']+=1
      start=p; mv=0; wt=0
    elif a.startswith('move'): mv+=1
    elif a=='wait': wt+=1
for k in ('empty','held'):
  n=held_legs[k+'_n']
  print(sys.argv[1], k, 'legs',n,'moves/leg %.1f bfs/leg %.1f excess %.1f waits/leg %.1f'%(held_legs[k+'_mv']/n, held_legs[k+'_bfs']/n, (held_legs[k+'_mv']-held_legs[k+'_bfs'])/n, held_legs[k+'_wait']/n))
