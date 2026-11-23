import random, json, sys
import design as D
# only bay-row segments directed; everything else two-way
rowkeys=[k for k in D.keys if k.startswith('r1_')]
def segfull(rowseg):
    return rowseg
def graph(rowseg):
    fw=[[] for _ in range(D.N)]; bw=[[] for _ in range(D.N)]
    for u,v,s in D.edges:
        if s is None or not s[0].startswith('r1_') or rowseg[s[0]]==s[1]:
            fw[u].append(v); bw[v].append(u)
    return fw,bw
def cost(rowseg):
    fw,bw=graph(rowseg)
    if max(D.bfs(fw,[0]))>=10**6 or max(D.bfs(bw,[0]))>=10**6: return 1e9
    tot=0
    for lc in D.loads:
        a=D.bfs(bw,lc); b=D.bfs(fw,lc)
        tot+=sum(a[x]+b[x] for x in D.acc)
    return tot/(len(D.acc)*len(D.loads))
print('row segments', rowkeys)
print('all east %.2f'%cost({k:1 for k in rowkeys}), 'all west %.2f'%cost({k:-1 for k in rowkeys}))
best=None
rnd=random.Random(1)
for r in range(20):
    seg={k:rnd.choice((1,-1)) for k in rowkeys}; c=cost(seg)
    imp=True
    while imp:
        imp=False
        for k in rowkeys:
            seg[k]=-seg[k]; c2=cost(seg)
            if c2<c-1e-9: c=c2; imp=True
            else: seg[k]=-seg[k]
    if best is None or c<best[0]: best=(c,dict(seg))
print('best row-only one-way %.2f'%best[0], best[1])
json.dump(best[1], open('design_row.json','w'))
