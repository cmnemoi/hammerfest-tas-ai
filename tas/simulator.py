"""Drives the simulator: one forked process per state (copy-on-write savestates)."""
import os, socket, subprocess, sys, time, re, json
from pathlib import Path
ROOT=str(Path(__file__).resolve().parents[1]); S=ROOT+'/build'
C='#0::#0::GameManager::SELF::current::'
P=C+'lists::4::0::'
FIELDS=dict(lvl=C+'world::currentId',x=P+'x',y=P+'y',dx=P+'dx',dy=P+'dy',st=P+'fl_stable',lives=P+'lives',lock=P+'fl_lockControls',bads=C+'lists::16::length',tmod='#0::#0::Timer::tmod')
class Tree:
    def __init__(s, us, load=100, wait=1, fields=FIELDS):
        s.names=['f','rng',*fields]; sk=f'{S}/tas{os.getpid()}.sock'
        if os.path.exists(sk): os.unlink(sk)
        s.l=socket.socket(socket.AF_UNIX); s.l.bind(sk); s.l.listen(4096); s.n=0
        s.p=subprocess.Popen([S+'/tasprobe',S+'/www',str(us),'0','tree',sk,str(load),str(wait),*fields.values()],stderr=subprocess.DEVNULL)
        s.root=s.get()
    def get(s):
        c,_=s.l.accept(); f=c.makefile('rw'); i,rows=f.readline().rstrip('\n').split('|')
        def v(x):
            m=re.search(r'\d+',x) if 'Rng' in x else None
            if m: return int(m[0])
            try: return float(x)
            except ValueError: return x
        return int(i),f,[dict(zip(s.names,map(v,r.split(',')))) for r in rows.split(';')]
    def expand(s,f,k,n):
        s.n+=1; f.write(f'E {s.n} {k or "-"} {n}\n'); f.flush(); return s.n
    @staticmethod
    def kill(f):
        try: f.write('Q\n'); f.flush(); f.close()
        except OSError: pass
