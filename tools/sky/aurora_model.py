import numpy as np
M=np.uint32
def pcg(v):
    v=v.astype(np.uint64)
    s=(v*747796405+2891336453)&0xffffffff
    w=(((s>>((s>>28)+4))^s)*277803737)&0xffffffff
    return ((w>>22)^w)&0xffffffff
def bits(p):
    b=p.astype(np.float32).view(np.uint32).astype(np.uint64); b[b==0x80000000]=0; return b
def h21(x,y):
    return (pcg(bits(x)^pcg((bits(y)+0x9e3779b9)&0xffffffff))>>8).astype(np.float32)/16777216.0
def vn(x,y):
    ix=np.floor(x).astype(np.float32); iy=np.floor(y).astype(np.float32); fx=x-ix; fy=y-iy
    fx=fx*fx*(3-2*fx); fy=fy*fy*(3-2*fy)
    a=h21(ix,iy);b=h21(ix+1,iy);c=h21(ix,iy+1);d=h21(ix+1,iy+1)
    return (a+(b-a)*fx)+((c+(d-c)*fx)-(a+(b-a)*fx))*fy
def fbm(x,y):
    s=0;a=0.5
    for i in range(5):
        s=s+a*vn(x,y); x=x*np.float32(2.03)+np.float32(1.7); y=y*np.float32(2.03)+np.float32(9.2); a*=0.5
    return s
def ss(e0,e1,x): t=np.clip((x-e0)/(e1-e0),0,1); return t*t*(3-2*t)
def aurora(dx,dy,dz,steps,clock=1234.5,nid=7.0):
    col=np.zeros(dx.shape+(3,),np.float32); n=steps
    for i in range(steps):
        fi=(i+0.5)*24.0/n; h=1+fi*0.06
        k=(h/np.maximum(dy,0.03))*0.35
        qx=dx*k+clock*0.01; qy=dz*k
        rip=vn(qx*0.6,qy*0.2+clock*0.05)*2
        cur=np.abs(np.sin(qx*1.1+rip+fbm(qx*0.5+nid,qy*0.5+nid)*3)); cur=(1-cur)**7
        fold=ss(0.25,0.75,fbm(qx*0.8+nid,qy*0.8+clock*0.02))
        a=cur*fold*(1-fi/24)
        c=np.array([0.25,1,0.62])*(1-ss(6,14,fi))+np.array([0.35,0.8,1.0])*ss(6,14,fi)
        c=c*(1-ss(14,23,fi))+np.array([0.95,0.45,0.85])*ss(14,23,fi)
        col+=c*a[...,None]*0.09*24/n
    return col*(ss(0,0.2,dy)*4.5)[...,None]
def dirs(W,H,yaw=0.6,pitch=0.55,fov=1.2):
    xs=(np.arange(W)+0.5)/W*2-1; ys=1-(np.arange(H)+0.5)/H*2
    X,Y=np.meshgrid(xs*np.tan(fov/2)*W/H,ys*np.tan(fov/2))
    f=np.array([np.sin(yaw)*np.cos(pitch),np.sin(pitch),np.cos(yaw)*np.cos(pitch)])
    r=np.cross([0,1,0],f); r/=np.linalg.norm(r); u=np.cross(f,r)
    d=f[None,None]+X[...,None]*r+Y[...,None]*u; d/=np.linalg.norm(d,axis=2,keepdims=True)
    return [d[...,i].astype(np.float32) for i in range(3)]
W,H=640,360
dx,dy,dz=dirs(W,H)
ref=aurora(dx,dy,dz,12)
tone=lambda c:np.clip(c/(1+c*0.18)*1.1,0,1)*255
R=tone(ref)
print('aurora max',ref.max(), 'pixels lit', (ref.max(2)>0.004).mean())
# half res + bilinear upsample
dx2,dy2,dz2=dirs(W//2,H//2); half=aurora(dx2,dy2,dz2,12)
import PIL.Image as I
up=np.stack([np.asarray(I.fromarray(half[...,c]).resize((W,H),I.BILINEAR)) for c in range(3)],2)
d=np.abs(tone(up)-R); print('half-res: max %.1f/255, px>1: %.2f%%, px>3: %.2f%%'%(d.max(),100*(d.max(2)>1).mean(),100*(d.max(2)>3).mean()))
# temporal: one frame later
d=np.abs(tone(aurora(dx,dy,dz,12,clock=1234.5+1/60))-R); print('1 frame later: max %.1f'%d.max())
import types
def fbmN(N):
    def f(x,y):
        s=0;a=0.5
        for i in range(N):
            s=s+a*vn(x,y); x=x*np.float32(2.03)+np.float32(1.7); y=y*np.float32(2.03)+np.float32(9.2); a*=0.5
        return s
    return f
full=fbm
for name,N in [('fold 4 oct',4),('fold 3 oct',3)]:
    g=fbmN(N); calls=[0]
    def mix(x,y,g=g):
        calls[0]+=1
        return full(x,y) if calls[0]%2==1 else g(x,y)
    globals()['fbm']=mix
    d=np.abs(tone(aurora(dx,dy,dz,12))-R); print(name,'max %.1f px>1 %.2f%%'%(d.max(),100*(d.max(2)>1).mean()))
    globals()['fbm']=full
