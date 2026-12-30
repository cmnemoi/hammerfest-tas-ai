import numpy as np
h=np.load('hud.npy').astype(np.float32); F=len(h)
rows="""10 11 12 13 14 15 16 17 18 19 19 20 21 21 22 23 24 25 26
27 28 29 30 31 32 33 34 34 35 35 36 37 37 38 39 40 41 41 42
43 43 44 44 45 45 46 47 47 48 48 49 50 50 51 52 52 53 54 55
55 56 57 58 58 59 60 61 62 62 62 63 64 65 65 65 66 66 67 67
68 69 69 70 70 71 71 72 73 73 74 75 76 76 77 77 79 80 80 81
81 81 83 83 84 84 85 85 85 86 86 87 87 87 88 88 89 90 90 91
91 92 92 92 93 93 94 95 95 96 96 96 96 96 97 97 0 99 99 99
100 100 101 101 101 101 101 101 101 101 101 103 103""".split()
lab={(i+1)*300:int(v) for i,v in enumerate(rows)}
def nrm(a): a=np.clip(a-150,0,105); return a
H=nrm(h)
# digit templates: left digit / right digit columns of 2-digit numbers, clean frames only
def split(n): return n//10,n%10
def cols(im): return im.sum(0)
ref=H[600]; c=np.where(H[600]. sum(0)>150)[0]; print('cols',c)
T={}
for f,n in lab.items():
    if 10<=n<100:
        for s,d in enumerate(split(n)): T.setdefault((s,d),[]).append(H[f])
mid=20 if False else int(np.median([12,27]))
def tm(s,d):
    a=np.median(T[(s,d)],0); m=np.zeros_like(a); 
    if s==0: m[:,8:19]=1
    else: m[:,18:29]=1
    return a*m
print(sorted(T.keys()))
tens={d:tm(0,d) for d in range(1,10)}; un={d:tm(1,d) for d in range(10)}
full={}
for n in range(10,100): full[n]=np.maximum(tens[n//10],un[n%10])
for n in (0,100,101,103): full[n]=np.median([H[f] for f,v in lab.items() if v==n],0)
ks=sorted(full); M=np.stack([full[k] for k in ks])
best=np.full((F,len(ks)),-1.0,np.float32)
Xs=H.reshape(F,-1); 
for dy in (-2,-1,0,1,2):
    R=np.roll(M,dy,1); R=R.reshape(len(ks),-1); R=R-R.mean(1,keepdims=True); R/=np.linalg.norm(R,axis=1,keepdims=True)
    X=Xs-Xs.mean(1,keepdims=True); X=X/(np.linalg.norm(X,axis=1,keepdims=True)+1e-3); best=np.maximum(best,X@R.T)
# monotone path (0 allowed first; the late '0' = hud glitch handled by free class)
order=[0]+list(range(10,104)); idx={k:i for i,k in enumerate(ks)}
E=np.stack([best[:,idx[n]] if n in idx else np.full(F,0.55,np.float32) for n in order],1)   # unseen (102): neutral score
E=E-0.0
z=best[:,idx[0]]; E[36000:,order.index(98)]=np.maximum(E[36000:,order.index(98)],z[36000:])
D=E[0].copy(); D[1:]=-1e9; B=np.zeros((F,len(order)),np.int8)
for f in range(1,F):
    st=D; mv=np.r_[-1e9,D[:-1]]; B[f]=mv>st; D=np.maximum(st,mv)+E[f]
p=len(order)-1; path=np.zeros(F,int)
for f in range(F-1,-1,-1): path[f]=order[p]; p-=B[f,p]
s=[(int(n),int(np.argmax(path==n))) for n in order]; ends=[x[1] for x in s[1:]]+[F]
acc=np.mean([path[f]==n or n==0 for f,n in lab.items()]); print('labels ok',acc)
import json; json.dump(s,open('splits.json','w'))
print([(n,round(f/30,1),round((e-f)/30,1)) for (n,f),e in zip(s,ends)])
