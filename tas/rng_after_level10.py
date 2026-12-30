"""Different ways to clear level 10 leave the RNG in different states."""
from level10 import *
import itertools
t.names  # driver names
h,x=to10(); base=x['rng']
out=scan(h,7.0,5.2,range(0,12),(39.0,39.5),budget=40)
W=[]
for k,a,n in out:
    i=next((i for i,r in enumerate(a) if r['lvl']==11),None)
    if i is not None: W.append((k,a[i]['f'],a[i]['rng']))
print('winners',len(W),'distinct rng states on entering 11:',len({w[2] for w in W})); print(W[:6])
def steps(a,b,lim=20000):
    u=a
    for n in range(lim):
        if u==b: return n
        u=(u>>1)^0x48000000 if u&1 else u>>1
print('draws used in level 10 by each winner:',[steps(base,w[2]) for w in W])
# does waiting alone change the future? idle 1..4 frames
