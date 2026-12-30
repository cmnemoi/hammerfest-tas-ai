import numpy as np
k=np.concatenate([np.load(f'dec{i}.npz')['keys'] for i in range(4)]); h=np.concatenate([np.load(f'dec{i}.npz')['hud'] for i in range(4)]).astype(float)
print(k.shape,h.shape); 
for j,n in enumerate('SULDR'): print(n,np.histogram(k[:,j],bins=[0,40,80,110,140,170,200,230,256])[0])
b=(h>150)
# median over 7 frames then change points between stable patterns
import itertools
F=len(b); sig=np.array([np.median(b[max(0,i-4):i+5],axis=0)>0.5 for i in range(0,F)]) if False else b
d=np.array([np.mean(b[i+6:i+12].mean(0).round()!=b[max(0,i-6):i].mean(0).round()) if 6<=i<F-12 else 0 for i in range(F)])
thr=0.02; cp=[];i=0
while i<F:
    if d[i]>thr:
        j=i
        while j<F and d[j]>thr: j+=1
        cp.append((i+int(np.argmax(d[i:j]))+6,d[i:j].max())); i=j
    else: i+=1
print(len(cp)); print([(round(c/30,1),round(float(v),3)) for c,v in cp])
np.save('keys.npy',k); np.save('hud.npy',h.astype(np.uint8))
