"""Replay our own level 10 solution (tas/level10.json) and compare it with the runner's keys on the same level."""
from level10 import *
h,x=to10(); start=int(x['f']); d=json.load(open(ROOT+'/tas/level10.json'))
res,last=play([('ours',h,[list(b) for b in d['seq']]+[['',4]]),('runner',h,blocks(7.0,int(7.2*39.5),39.5))])
for k,a in res.items():
    dead=next(r['f'] for r in a if r['bads']==0); out=next(r['f'] for r in a if r['lvl']==11)
    print(f"{k}: level starts at frame {start}, last enemy dead at {dead:.0f}, Igor leaves at {out:.0f} ({(out-start)/40:.2f} s)")
