import subprocess,sys,numpy as np
i=int(sys.argv[1]); N=4; D=1548.0; a=i*D/N
# region: x 0..366, y 324..360 : keys + HUD (level number)
W,H=366,36
p=subprocess.Popen(['ffmpeg','-v','error','-ss',f'{a:.3f}','-i','wr.mp4','-t',f'{D/N:.3f}','-an','-vf',f'crop={W}:{H}:0:324','-f','rawvideo','-pix_fmt','rgb24','-threads','1','-'],stdout=subprocess.PIPE)
K=dict(S=(67,28),U=(107,14),L=(92,28),D=(107,28),R=(121,28)); keys=[];hud=[]
while True:
    b=p.stdout.read(W*H*3)
    if len(b)<W*H*3: break
    f=np.frombuffer(b,np.uint8).reshape(H,W,3)
    keys.append([f[y-5:y+6,x-5:x+6,1].mean() for x,y in K.values()])
    hud.append(f[22:36,335:365].min(axis=2))
np.savez(f'dec{i}.npz',keys=np.array(keys,np.float32),hud=np.array(hud))
print(i,len(keys))
