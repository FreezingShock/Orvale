import json, math, io, base64, sys
from PIL import Image, ImageDraw
SHADE=(0x3A,0x3F,0x6B)
def hx(h): return tuple(int(h[i:i+2],16) for i in (1,3,5))
FACES=[((0,1,0),1.0),((0,-1,0),.55),((1,0,0),.8),((-1,0,0),.7),((0,0,1),.88),((0,0,-1),.62)]
def rot(p,yaw,pitch):
    x,y,z=p; c,s=math.cos(yaw),math.sin(yaw)
    x,z=x*c+z*s,-x*s+z*c
    c,s=math.cos(pitch),math.sin(pitch)
    y,z=y*c-z*s,y*s+z*c
    return x,y,z
def render(pieces,size=72,yaw=0.785,pitch=0.52,ss=3):
    if not pieces: return None
    polys=[]
    for p in pieces:
        mn,mx,col,gl=p[0:3],p[3:6],hx(p[6]),p[7]
        ctr=rot([(a+b)/2 for a,b in zip(mn,mx)],yaw,pitch)
        for n,l in FACES:
            nz=rot(n,yaw,pitch)[2]
            if nz<=0.001: continue
            ax=[i for i in range(3) if n[i]!=0][0]; sgn=n[ax]
            o=[i for i in range(3) if i!=ax]
            pts=[]
            for a,b in ((0,0),(1,0),(1,1),(0,1)):
                q=[0,0,0]; q[ax]=mx[ax] if sgn>0 else mn[ax]
                q[o[0]]=(mn,mx)[a][o[0]]; q[o[1]]=(mn,mx)[b][o[1]]
                pts.append(rot(q,yaw,pitch))
            if gl: c=col
            else: c=tuple(int(col[k]*l+SHADE[k]*(1-l)*.9) for k in range(3))
            polys.append((ctr[2]+sum(p_[2] for p_ in pts)/4*0.01,pts,c))
    xs=[q[0] for _,ps,_ in polys for q in ps]; ys=[q[1] for _,ps,_ in polys for q in ps]
    w=max(max(xs)-min(xs),max(ys)-min(ys)) or 1
    S=size*ss; sc=S*0.86/w; cx=(max(xs)+min(xs))/2; cy=(max(ys)+min(ys))/2
    im=Image.new('RGBA',(S,S),(0,0,0,0)); d=ImageDraw.Draw(im)
    polys.sort(key=lambda t:-t[0])  # far (large z, away) first? z toward camera = negative
    for _,ps,c in polys:
        d.polygon([(S/2+(q[0]-cx)*sc,S/2-(q[1]-cy)*sc) for q in ps],fill=c+(255,))
    im=im.resize((size,size),Image.LANCZOS)
    b=io.BytesIO(); im.save(b,'WEBP',quality=90,method=6)
    return 'data:image/webp;base64,'+base64.b64encode(b.getvalue()).decode()
