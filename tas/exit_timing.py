"""How close behind the last enemy can Igor leave level 10? Answer: 1 frame."""
from level10 import *
h,x=to10(); f0=int(x['f'])
seq=blocks(7.0,int(7.2*39.5),39.5)            # winning replay (d=0): last enemy gone 376, exit 430
def cut(b,n):
    o=[];
    for k,m in b:
        if n<=0: break
        o.append([k,min(m,n)]); n-=m
    return o
res,last=play([(0,h,cut(seq,308-f0))]); node=last[0]; print({k:res[0][-1][k] for k in('f','x','y','bads')})
rest=seq[:]; n=308-f0
while n>0:
    if rest[0][1]<=n: n-=rest[0][1]; rest.pop(0)
    else: rest[0]=[rest[0][0],rest[0][1]-n]; n=0
its=[(g,node,(cut(rest,g-308) if g>308 else [])+[['L',440-g]]) for g in range(309,321)]
its.append(('ref',node,cut(rest,137)))
for c in range(0,len(its),10):
    r,l=play(its[c:c+10])
    for k in r:
        a=r[k]; z=next((q['f'] for q in a if q['bads']==0),None); e=next((q for q in a if q['lvl']==11),None); dead=next((q['f'] for q in a if q['kill']=='true' or (isinstance(q['lives'],float) and q['lives']<6)),None)
        ys=[(q['f'],round(q['y'])) for q in a if isinstance(q['y'],float) and q['lvl']==10]; print(k,'last enemy',z,'exit',e and e['f'],'gap',e and z and e['f']-z,'dead',dead,'lowest y',max(ys,key=lambda v:v[1]))
    for hh in l.values(): t.kill(hh)
