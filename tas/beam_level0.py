"""Beam search on level 0, down the well to level 1. Usage: beam_level0.py FRAMES_PER_MOVE BEAM_WIDTH SECONDS"""
import sys
from simulator import *
US=1791142419001000; K=int(sys.argv[1]); W=int(sys.argv[2]); LIMIT=float(sys.argv[3])
def cost(s):  # distance to the well opening, then depth inside it
    dx=abs(s['x']-230); return dx+0.4*max(0,s['y']-300) if dx>30 else -s['y']
t=Tree(US,100,1); _,f,r=t.root; t.expand(f,'',24); _,g,r=t.get(); t.kill(f)
beam=[(0,g,[('',24)])]; seen=set(); t0=time.time(); n=0; sol=None; d=0
while beam and not sol and time.time()-t0<LIMIT:
    d+=1; new=[]
    for c in range(0,len(beam),6):
        q={}
        for _,f,seq in beam[c:c+6]:
            for m in ['L','R','U','LU','RU','']: q[t.expand(f,m,K)]=seq+[(m,K)]
        for _ in range(len(q)):
            i,h,rows=t.get(); n+=1; s=rows[-1]; seq=q[i]
            hit=[x['f'] for x in rows if x['lvl']!=0]
            if hit and (not sol or hit[0]<sol[0]): sol=(hit[0],seq,rows)
            if not isinstance(s['x'],float): t.kill(h); continue
            key=(round(s['x']/4),round(s['y']/5),round(s['dy']/2),s['st'])
            if key in seen: t.kill(h); continue
            seen.add(key); new.append((cost(s),h,seq))
        for _,f,_s in beam[c:c+6]: t.kill(f)
        new.sort(key=lambda z:z[0]); [t.kill(z[1]) for z in new[W:]]; new=new[:W]
    beam=new
    if beam: print(d,'f',125+d*K,'best',round(beam[0][0]),'live',len(beam),'sims',n,f'{time.time()-t0:.0f}s',flush=True)
if sol:
    s=sol[2][-1]; print('SOL level change at frame',sol[0],sol[1]); print({k:s[k] for k in('f','lvl','x','y','rng')})
    json.dump(dict(us=US,hit=sol[0],seq=sol[1],end=s),open(ROOT+'/tas/level0.json','w'))
for _,h,_s in beam: t.kill(h)
