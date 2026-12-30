"""Replay the level 0 solution and check that it ends exactly where the search left it."""
from simulator import *
d=json.load(open(ROOT+'/tas/level0.json')); t=Tree(d['us']); _,f,r=t.root
for k,n in d['seq']:
    t.expand(f,k,n); _,g,r=t.get(); t.kill(f); f=g
end=r[-1]; t.kill(f)
for k in ('f','lvl','x','y','rng'): print(k,end[k],'expected',d['end'][k],'OK' if end[k]==d['end'][k] else 'DIFFERENT')
sys.exit(any(end[k]!=d['end'][k] for k in ('f','lvl','x','y','rng')))
