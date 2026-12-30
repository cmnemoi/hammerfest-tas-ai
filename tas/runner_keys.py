"""Keys held by the runner in the record video, as simulator input."""
import numpy as np,subprocess,sys
from concurrent.futures import ThreadPoolExecutor
from simulator import S,ROOT
k=np.load(ROOT+'/analysis/runner_keys.npy'); TH=dict(S=170,U=150,L=150,D=150,R=150); on=np.stack([k[:,j]>TH[n] for j,n in enumerate('SULDR')],1)
def script(t0,t1,off,fps=40.0,start=101):
    """game frame g (after `start`) <- video time t0+(g-off)/fps"""
    toks=['100','c210,260','1']; h=set(); n=0
    if off: toks.append(str(off))
    for g in range(int((t1-t0)*fps)):
        s={c for j,c in enumerate('SULDR') if on[min(len(on)-1,int(round((t0+g/fps)*30))),j]}
        if s!=h:
            if n: toks.append(str(n)); n=0
            toks+=['-'+c for c in h-s]+['+'+c for c in s-h]; h=s
        n+=1
    return toks+[str(n)]
C='#0::#0::GameManager::SELF::current::'; P=C+'lists::4::0::'
def run(toks,q):
    o=subprocess.run([S+'/tasprobe',S+'/www','1791142419001000','0']+toks+['?'+x for x in q],capture_output=True,text=True).stdout
    return [l.split(' = ')[-1] for l in o.strip().splitlines()][-len(q):]
if __name__=='__main__':
    i0=np.where(on[:,4])[0]; print('presses until 9s:'); 
    for j,n in enumerate('SULDR'):
        d=np.diff(np.r_[0,on[:330,j].astype(int),0]); print(n,[(round(a/30,2),b-a) for a,b in zip(np.where(d==1)[0],np.where(d==-1)[0])])
    Q=[C+'world::currentId',P+'x',P+'y',C+'fl_warpStart',P+'lives']
    with ThreadPoolExecutor(4) as ex:
        for off,r in zip(range(0,60,3),ex.map(lambda o:run(script(4.4,6.6,o),Q),range(0,60,3))): print(off,r)
