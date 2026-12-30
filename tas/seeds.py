"""How grouped are the four level 10 enemies with this seed, compared with nearby seeds?"""
import subprocess
from concurrent.futures import ThreadPoolExecutor
from runner_keys import S,C,script
import numpy as np
toks=script(4.4,6.6,18); B=C+'lists::16::'
def one(us):
    o=subprocess.run([S+'/tasprobe',S+'/www',str(us),'0']+toks+['108']+['?'+B+f'{i}::x' for i in range(4)]+['?'+C+'world::currentId'],capture_output=True,text=True).stdout
    v=[l.split(' = ')[-1] for l in o.strip().splitlines()][-5:]
    try: x=[float(a) for a in v[:4]]; return us,v[4],round(max(x)-min(x)),[round(a) for a in x]
    except ValueError: return us,v,None,None
b=1791142419001000
with ThreadPoolExecutor(2) as ex: R=list(ex.map(one,[b]+[b+i for i in (1,2,3)]+[b+1000*i for i in range(1,37)]))
print('his seed',R[0]); print('+1..3 us',R[1:4]); s=[r[2] for r in R if r[2] is not None]; print('spread of 4 enemies over',len(s),'seeds: min/median/max',min(s),np.median(s),max(s),'rank of his',sorted(s).index(R[0][2])+1)
