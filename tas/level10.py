"""Clear level 10 with the runner's keys, trying several alignments."""
from runner_replay import *
def evs(a):
    ev=[];p=None
    for x in a:
        c=(x['lvl'],x['bads'],x['lives'])
        if c!=p: ev.append((int(x['f']),*(int(v) if isinstance(v,float) else v for v in c))); p=c
    return ev
def scan(node,tv,dur,ds,fpss,batch=12,budget=50):
    """try alignments: wait d frames, then play the keys read from video time tv on"""
    t0=time.time(); out=[]; its=[((d,q),node,([['',d]] if d else [])+blocks(tv,int(dur*q),q)) for q in fpss for d in ds]
    for c in range(0,len(its),batch):
        if time.time()-t0>budget: print('cut',c,'/',len(its)); break
        res,last=play(its[c:c+batch])
        out+=[(k,res[k],last[k]) for k in res]
    return out
def to10():
    res,last=play([(0,f,[['',18]]+blocks(4.4,int(2.0*39.5),39.5))]); h=last[0]; n=0
    while True:
        r2,l2=play([(0,h,[['',1]])]); t.kill(h); h=l2[0]; x=r2[0][-1]; n+=1
        if x['lvl']==10 and x['bads']==4: return h,x
        assert n<80
if __name__=='__main__':
    h,x=to10(); print('level 10 live at',x)
    # video: enemies/player visible at ~7.13 s ; first key at 6.77 (L held until 7.37)
    out=scan(h,7.0,7.2,range(0,16),(39.0,39.5,40.0),budget=48)
    def sc(o):
        a=o[1]; b=[x for x in a if x['lvl']==11]; m=min([x['bads'] for x in a if x['lvl']==10 and isinstance(x['bads'],float)])
        return (0,b[0]['f']) if b else (1,m)
    out.sort(key=sc)
    for o in out[:12]: print(o[0],evs(o[1]),{q:o[1][-1][q] for q in('x','y')})
    print(sum(sc(o)[0]==0 for o in out),'of',len(out),'reach 11')
