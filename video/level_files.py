import json,re,glob,subprocess,sys,numpy as np
from concurrent.futures import ThreadPoolExecutor
A='.'; import os; os.makedirs('dossiers',exist_ok=True); R=json.load(open('ana.json')); T0=3.03
k=np.load('keys.npy'); on=np.stack([k[:,j]>t for j,t in enumerate((170,150,150,150,150))],1)
c=np.concatenate([np.load(f'bm{i}.npz')['c'] for i in range(4)]); b=c[:,0]>.6; dd=np.diff(np.r_[0,b.astype(int),0]); ev=[(a/30-T0,int(c[a,1])) for a in np.where(dd==1)[0]]
deaths={43:394.6,44:420.3,48:487.3,75:908.3,87:1117.3,91:1186.3,99:1369.0}
files=sorted(glob.glob('../../hammerfest-tas/games/hammerfest-deluxe/src/levels/adventure/level*.lvl'))
def one(r):
    n=r['n']; end=2.6+sum(x['t'] for x in R if x['n']<=n) ; s0=end-r['t']
    s=open(files[n]).read(); g=re.findall(r'<plateformes>([^<]*)',s)[0]; g=re.sub(r'\s','',g)
    # map is stored column by column: 20 columns x 25 rows
    H=25; W=len(g)//H; m=[[g[x*H+y] for x in range(W)] for y in range(H)]
    ent=[(b2,float(x),float(y)) for b2,x,y in re.findall(r'<bad id="bad_(\w+)"[^>]*x="([\d.]+)" y="([\d.]+)"',s)]
    p=re.findall(r'<player[^>]*x="([\d.]+)" y="([\d.]+)"',s)
    ray=re.findall(r'<r [^>]*/?>',s)
    for i,(bb,x,y) in enumerate(ent):
        if int(y)<H and int(x)<W: m[int(y)][int(x)]=bb[0].upper() if bb!='spear' else '^'
    if p: m[int(float(p[0][1]))][int(float(p[0][0]))]='@'
    txt='\n'.join(''.join('#' if q=='1' else '.' if q=='0' else q if not q.isalpha() or q.isupper() else q for q in row) for row in m)
    a=int((s0+T0)*30); o=on[a:int((end+T0)*30)]; pr=[]
    for j,nm in enumerate(('BOMBE','HAUT','GAUCHE','BAS','DROITE')):
        d=np.diff(np.r_[0,o[:,j].astype(int),0]); pr+=[(round(u/30,2),nm,round((v-u)/30,2)) for u,v in zip(np.where(d==1)[0],np.where(d==-1)[0])]
    pr.sort(); script=re.findall(r'<script[^>]*><!\[CDATA\[(.*?)\]\]>',s,re.S); 
    try: h=[re.sub(r'\s+',' ',re.sub(r'<[^>]+>','',x['content'])) for x in json.load(open(f'h4a/{n}.json'))][:2]
    except Exception: h=[]
    d=dict(niveau=n,duree_wr=round(r['t'],2),meilleur_segment_gsk8=r['best'],perdu=None if r['lost'] is None else round(r['lost'],2),chrono_debut=round(s0,2),mort_igor_a=round(deaths[n]-s0,1) if n in deaths else None,ennemis={q:v for q,v in r['kinds'].items()},morts_ennemis_s=[(round(t-s0,2),x) for t,x in ev if s0+1<=t<=end+.6],bombes_posees=r['bombs'],part_sans_touche=round(r['idle'],2),rayons=ray,hamm4all=h)
    open(f'{A}/dossiers/{n:03d}.txt','w').write(json.dumps(d,ensure_ascii=False,indent=1)+'\n\nCARTE (@ Igor, # plateforme, lettre = rayon/champ ou initiale d ennemi, ^ pique)\n'+txt+'\n\nTOUCHES (instant s, touche, duree s)\n'+'; '.join(f'{x} {y} {z}' for x,y,z in pr)+'\n\nSCRIPT\n'+(script[0][:2500] if script else ''))
    dur=r['t']-0.4; N=min(40,max(20,int(dur*2.5))); fps=N/dur; cols=8; rows=-(-N//cols)
    subprocess.run(['ffmpeg','-v','error','-y','-ss',f'{s0+T0+1.0:.2f}','-i','wr.mp4','-t',f'{dur:.2f}','-vf',f"fps={fps:.4f},crop=292:344:146:2,scale=238:-1:flags=lanczos,drawtext=text='%{{expr\\:t+1.0}}':fontcolor=yellow:fontsize=16:x=0:y=0:box=1:boxcolor=black,tile={cols}x{rows}",'-frames:v','1','-q:v','3',f'{A}/dossiers/{n:03d}.jpg'])
    return n
sel=[r for r in R if not sys.argv[1:] or int(sys.argv[1])<=r['n']<=int(sys.argv[2])]
with ThreadPoolExecutor(4) as ex: list(ex.map(one,sel))
