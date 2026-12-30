import subprocess,sys,numpy as np
i=int(sys.argv[1]); D=1548.0/4; W,H=292,340
p=subprocess.Popen(['ffmpeg','-v','error','-ss',f'{i*D:.3f}','-i','wr.mp4','-t',f'{D:.3f}','-an','-vf',f'crop={W}:{H}:146:4','-f','rawvideo','-pix_fmt','gray','-threads','1','-'],stdout=subprocess.PIPE)
out=[];mean=[];prev=None;mot=[]
while True:
    b=p.stdout.read(W*H)
    if len(b)<W*H: break
    f=np.frombuffer(b,np.uint8).reshape(H,W)
    c=(f>205).mean(0)[12:-12]                 # share of bright rows per column
    out.append((c.max(),int(c.argmax())+12)); mean.append(f.mean())
    g=f[::4,::4].astype(np.int16); mot.append(0 if prev is None else np.abs(g-prev).mean()); prev=g
np.savez(f'bm{i}.npz',c=np.array(out,np.float32),m=np.array(mean,np.float32),mo=np.array(mot,np.float32))
