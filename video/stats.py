import json,re,glob,numpy as np
from collections import Counter
best=dict(zip(range(10,104),[5.44,7.48,10.54,8.82,8.17,8.64,11.81,9.84,7.84,8.81,7.87,10.44,8.72,9.29,9.02,8.21,7.94,9.29,8.42,7.49,14.99,10.24,8.49,8.09,13.79,14.82,12.47,None,11.05,9.12,10.24,11.59,8.79,10.90,12.05,8.49,9.34,15.64,8.99,12.89,10.44,9.17,12.64,14.24,9.63,10.01,12.29,12.54,13.64,5.04,10.98,13.19,19.11,15.04,7.89,17.64,10.62,14.49,12.79,11.20,11.44,14.51,15.17,19.52,8.69,10.64,16.45,12.29,7.68,8.91,12.96,18.97,3.79,14.59,18.47,16.42,14.56,17.89,12.59,10.29,16.49,14.26,20.62,13.02,11.77,33.62,36.69,17.16,7.01,11.99,25.81,88.04,3.90,5.66]))
off="9 19 30 40 49 60 73 85 95 109 119 137 148 158 168 177 189 199 207 217 232 244 253 263 277 297 313 None 338 349 362 376 386 411 434 447 460 483 499 515 527 538 557 574 584 None 608 625 640 646 657 675 697 713 724 750 767 787 804 822 839 855 874 None 903 914 932 947 955 964 980 1006 1010 1027 1049 1076 1097 1134 1147 1161 1178 1199 1234 1246 1264 1282 1325 1350 1363 1387 1415 1495 1499 1505.5".split()
off=dict(zip(range(10,104),[None if x=='None' else float(x) for x in off])); 
sp=dict(json.load(open('splits.json'))); hud={n:f/30 for n,f in sp.items()}
hud[102]=1499.6;hud[103]=1503.5
LAG=1.5; T0=3.03
end={n:hud[n+1]-LAG-T0 for n in range(10,102)}; end[102]=1498.9;end[103]=1505.46
d=[(n,round(end[n]-off[n],1)) for n in end if off.get(n)]; print('check end-official (0..1 expected):',Counter(int(np.floor(v)) for _,v in d),[x for x in d if not -0.3<=x[1]<=1.3])
start={n:end[n-1] if n>10 else 2.6 for n in end}
c=np.concatenate([np.load(f'bm{i}.npz')['c'] for i in range(4)]); b=c[:,0]>.6; dd=np.diff(np.r_[0,b.astype(int),0]); ev=[a/30-T0 for a in np.where(dd==1)[0]]
k=np.load('keys.npy'); on=np.stack([k[:,j]>t for j,t in enumerate((170,150,150,150,150))],1)
L=sorted(glob.glob('../../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level*.lvl')); bad={i:Counter(re.findall(r'<bad id="bad_(\w+)"',open(f).read())) for i,f in enumerate(L)}
rows=[]
for n in range(10,104):
    s,e=start[n],end[n]; K=[x for x in ev if s+1<=x<=e+.6]; a,z=int((s+T0+1.5)*30),int((e+T0)*30); o=on[a:z]
    S=int((np.diff(o[:,0].astype(int))==1).sum()); idle=(~o.any(1)).mean() if len(o) else 0
    rows.append(dict(n=n,t=e-s,best=best[n],lost=None if best[n] is None else e-s-best[n],bads=sum(bad[n].values()),kinds=dict(bad[n]),kills=len(K),first=(K[0]-s) if K else None,spread=(K[-1]-K[0]) if K else None,exit=(e-K[-1]) if K else None,bombs=S,idle=float(idle)))
json.dump(rows,open('ana.json','w'))
R=[r for r in rows if r['n']<=100]; tot=sum(r['t'] for r in rows)
print('total',tot,'lost vs own best',sum(r['lost'] for r in rows if r['lost'] is not None and r['n'] not in(38,)))
nb=[r for r in R if r['kills'] and r['n']%10]
print('phases sum  transition',1.5*len(nb),'first',sum(r['first']-1.5 for r in nb),'spread',sum(r['spread'] for r in nb),'exit',sum(r['exit'] for r in nb),'n',len(nb),'time',sum(r['t'] for r in nb))
print('one-burst (<1.2s)',[r['n'] for r in nb if r['spread']<1.2])
print('medians',{q:round(float(np.median([r[q] for r in nb])),2) for q in('t','first','spread','exit','bombs','idle')})
for a,z in((10,19),(20,29),(30,39),(40,49),(50,59),(60,69),(70,79),(80,89),(90,99),(100,103)):
    g=[r for r in rows if a<=r['n']<=z]; print(a,z,'t',round(sum(r['t'] for r in g),1),'lost',round(sum(r['lost'] or 0 for r in g),1))
print('most lost'); 
for r in sorted(R,key=lambda r:-(r['lost'] or 0))[:16]: print(r['n'],{q:(round(r[q],1) if isinstance(r[q],float) else r[q]) for q in('t','best','lost','bads','kills','first','spread','exit','bombs')},r['kinds'])
print('longest exits',[(r['n'],round(r['exit'],1)) for r in sorted(nb,key=lambda r:-r['exit'])[:12]]); print('longest spread',[(r['n'],round(r['spread'],1),r['bads']) for r in sorted(nb,key=lambda r:-r['spread'])[:16]])
