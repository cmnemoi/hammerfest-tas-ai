"""Replay the runner's decoded keys level by level; per level, try several alignments and keep the best ones."""
import sys
from simulator import *; from runner_keys import on
sp=dict(json.load(open(ROOT+'/analysis/splits.json'))); V=lambda f:f/30
def keyat(t): i=min(len(on)-1,max(0,int(round(t*30)))); return ''.join(c for j,c in enumerate('SULDR') if on[i,j])
def blocks(t0,n,fps):
    out=[]
    for g in range(n):
        k=keyat(t0+g/fps)
        if out and out[-1][0]==k: out[-1][1]+=1
        else: out.append([k,1])
    return out
F=dict(lvl=C+'world::currentId',x=P+'x',y=P+'y',lives=P+'lives',kill=P+'fl_kill',lock=P+'fl_lockControls',bads=C+'lists::16::length',st=P+'fl_stable')
t=Tree(1791142419001000,100,1,F); _,f,r=t.root
def play(items):
    """items: list of (key,handle,blocks); run in parallel, one move each round; yields rows"""
    live={}; res={k:[] for k,_,_ in items}; last={}
    for k,h,b in items: live[t.expand(h,b[0][0],b[0][1])]=(k,b,1)
    while live:
        i,h,rows=t.get(); k,b,j=live.pop(i); res[k]+=rows
        if j<len(b): live[t.expand(h,b[j][0],b[j][1])]=(k,b,j+1); t.kill(h)
        else: last[k]=h
    return res,last
if __name__=='__main__':
    # level 0
    off=int(sys.argv[1]) if len(sys.argv)>1 else 18
    its=[(o,f,[['',o]]+blocks(4.4,130,40)) for o in (15,18,21,24)]
    res,last=play(its)
    for o in res:
        a=res[o]; l=[x['lvl'] for x in a]; g=next((i for i,x in enumerate(l) if x==10),None)
        print(o,'levels',sorted(set(l)),'lvl10 at',a[g]['f'] if g is not None else None,{k:a[-1][k] for k in('f','lvl','x','y','lock','bads','lives')})
    for h in last.values(): t.kill(h)
