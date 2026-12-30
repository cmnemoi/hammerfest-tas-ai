"""Failed attempt: beam search on level 2 freezes the enemy but never finishes. Kept as a reference. Usage: beam_level2.py FRAMES_PER_MOVE BEAM_WIDTH SECONDS"""
import sys
from simulator import *
K,W,LIMIT=int(sys.argv[1]),int(sys.argv[2]),float(sys.argv[3])
B=C+'lists::16::0::'
F=dict(lvl=C+'world::currentId',x=P+'x',y=P+'y',dx=P+'dx',dy=P+'dy',st=P+'fl_stable',lives=P+'lives',kill=P+'fl_kill',bads=C+'lists::16::length',bombs=C+'lists::5::length',bx=B+'x',by=B+'y',bdx=B+'dx',fz=B+'fl_freeze',kn=B+'fl_knock',hu=C+'huTimer')
sol0=json.load(open(ROOT+'/tas/level0.json')); t=Tree(sol0['us'],100,1,F); _,f,r=t.root
def go(f,k,n): t.expand(f,k,n); _,g,r=t.get(); t.kill(f); return g,r
for k,n in sol0['seq']: f,r=go(f,k,n)
wait=0
while not(r[-1]['lvl']==2 and r[-1]['st']=='true') and wait<800: f,r=go(f,'',4); wait+=4
s=r[-1]; F0=s['f']; print('start',{k:s[k] for k in('f','lvl','x','y','bads','bx','by','fz','bombs','lives')},flush=True)
def cost(s):
    if s['bads']==0: return -5000-s['y']-(0 if s['y']<460 else 500)      # phase 2: leave by the bottom
    if not isinstance(s['bx'],float): return 900
    d=abs(s['x']-s['bx'])+1.3*abs(s['y']-s['by'])
    if s['fz']=='true': return 300+d-(200 if abs(s['bdx'] or 0)>1 else 0)          # frozen: go kick it
    return 1000+d-(120 if s['bombs'] else 0)                               # else: get close with a bomb
beam=[(0,f,[])]; seen=set(); t0=time.time(); n=0; sol=None; d=0; ph=set()
while beam and not sol and time.time()-t0<LIMIT:
    d+=1; new=[]
    for c in range(0,len(beam),6):
        q={}
        for _,f,seq in beam[c:c+6]:
            for m in ['L','R','U','LU','RU','','S']: q[t.expand(f,m,K)]=seq+[(m,K)]
        for _ in range(len(q)):
            i,h,rows=t.get(); n+=1; s=rows[-1]; seq=q[i]
            hit=[x['f'] for x in rows if x['lvl']==3]
            if hit and (not sol or hit[0]<sol[0]): sol=(hit[0],seq,s)
            if not isinstance(s['x'],float) or s['kill']=='true' or s['lives']!=6: t.kill(h); continue
            key=(round(s['x']/8),round(s['y']/10),s['st'],s['bads'],s['bombs'],s['fz'],round((s['bx'] if isinstance(s['bx'],float) else 0)/10))
            if key in seen: t.kill(h); continue
            seen.add(key); new.append((cost(s),h,seq,s))
        for z in beam[c:c+6]: t.kill(z[1])
        # keep a few of each phase so that approach, freeze and kick stay represented
        new.sort(key=lambda z:z[0]); keep=[]; cnt={}
        for z in new:
            g=(z[3]['bads'],z[3]['fz'],z[3]['bombs'])
            if len(keep)<W and cnt.get(g,0)<W//2: keep.append(z); cnt[g]=cnt.get(g,0)+1
            else: t.kill(z[1])
        new=keep
    beam=[z[:3] for z in new]
    if new:
        b=new[0][3]; p=(b['bads'],b['fz'],b['bombs']>0)
        if p not in ph or d%8==0: ph.add(p); print(d,'f',b['f'],'cost',round(new[0][0]),{k:b[k] for k in('x','y','bads','bx','by','fz','bombs')},'live',len(beam),'sims',n,f'{time.time()-t0:.0f}s',flush=True)
if sol: print('SOLVED frame',sol[0],'level time',(sol[0]-F0)/40,'s'); json.dump(dict(us=sol0['us'],wait=wait,start=F0,hit=sol[0],seq=sol[1]),open(S+'/sol2.json','w')); print(sol[1])
else: print('no solution',n)
for z in beam: t.kill(z[1])
