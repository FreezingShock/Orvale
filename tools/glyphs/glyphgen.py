#!/usr/bin/env python3
"""Orvale glyph tool: one 7x7 source file in, everything else out.

  python3 glyphgen.py check  SRC.g7                 validate (grid, size, connectivity, code clashes)
  python3 glyphgen.py rust   SRC.g7 > glyphs_new.rs  paste-ready entries for crates/orvale_core/src/glyphs.rs
  python3 glyphgen.py json   SRC.g7 > glyphs.json    Codex data: [{code,name,colour,uses,rows(14x14 'X'/'.')}]
  python3 glyphgen.py sheet  SRC.g7 OUT.png [GLYPHS_RS]   preview beside the existing set (GLYPHS_RS = glyphs.rs)

Style rules enforced here are in STYLE.md. Pixels are doubled: 7x7 logical -> 14x14 font grid. The in-game drop
shadow (sprite.rs draw_mono) is the same shape one 14-grid cell down and right in main*0.3.
"""
import sys, re, json
CHAT = {'black':(0,0,0),'darkblue':(0,0,170),'darkgreen':(0,170,0),'darkaqua':(0,170,170),'darkred':(170,0,0),
 'darkpurple':(170,0,170),'gold':(255,170,0),'gray':(170,170,170),'darkgray':(85,85,85),'blue':(85,85,255),
 'green':(85,255,85),'aqua':(85,255,255),'red':(255,85,85),'lightpurple':(255,85,255),'yellow':(255,255,85),'white':(255,255,255)}

def parse(path):
    out=[]; cur=None
    for line in open(path,encoding='utf8'):
        line=line.rstrip('\n')
        if line.startswith('#') or not line.strip():
            if cur is None: continue
            if not line.strip() and cur and len(cur['rows'])==7: out.append(cur); cur=None
            continue
        if line.startswith('@'):
            head,_,uses=line[1:].partition('|'); code,name,col=head.split()
            cur=dict(code=code,name=name,colour=col,uses=uses.strip(),rows=[])
        elif cur is not None: cur['rows'].append(line.strip())
    if cur: out.append(cur)
    return out

def check(gs):
    ok=True; seen={}
    for g in gs:
        r=g['rows']; p=f"{g['code']} {g['name']}"
        if len(r)!=7 or any(len(x)!=7 or set(x)-set('X.') for x in r): print('BAD GRID',p); ok=False; continue
        if g['colour'] not in CHAT: print('BAD COLOUR',p); ok=False
        if g['code'] in seen: print('CODE CLASH',p,seen[g['code']]); ok=False
        seen[g['code']]=g['name']
        n=sum(x.count('X') for x in r)
        xs=[i for x in r for i,c in enumerate(x) if c=='X']; ys=[j for j,x in enumerate(r) for c in x if c=='X']
        full=(max(xs)-min(xs)==6 or max(ys)-min(ys)==6)
        # connected pieces (4-neighbour)
        seen_c=set(); comp=0
        for y in range(7):
            for x in range(7):
                if r[y][x]=='X' and (x,y) not in seen_c:
                    comp+=1; st=[(x,y)]
                    while st:
                        a,b=st.pop()
                        if (a,b) in seen_c or not(0<=a<7 and 0<=b<7) or r[b][a]!='X': continue
                        seen_c.add((a,b)); st+=[(a+1,b),(a-1,b),(a,b+1),(a,b-1)]
        warn=[]
        if not 13<=n<=43: warn.append(f'{n} px (set range 13-43)')
        if not full: warn.append('does not span the 7x7 box')
        if comp>6: warn.append(f'{comp} separate pieces')
        print(f'{p:28s} {n:2d}px {comp} piece(s) '+('; '.join('WARN '+w for w in warn) if warn else 'ok'))
    return ok

def d14(rows): return [''.join(c*2 for c in r) for r in rows for _ in (0,1)]

def rust(gs):
    for g in gs:
        print(f'    (\n        "{g["code"]}",\n        "{g["name"]}",\n        [')
        for r in d14(g['rows']): print(f'            "{r}",')
        print('        ],\n    ),')

def js(gs):
    print(json.dumps([dict(code=g['code'],name=g['name'].replace('_',' '),colour=g['colour'],uses=g['uses'],rows=d14(g['rows'])) for g in gs],indent=1))

def load_existing(rs):
    t=open(rs).read()
    for c,n,b in re.findall(r'\(\s*"([0-9A-F]+)",\s*"(\w+)",\s*\[(.*?)\],\s*\)',t,re.S):
        rows=re.findall(r'"([X.]{14})"',b); yield dict(code=c,name=n,rows=[r[::2] for r in rows[::2]])

def sheet(gs,out,rs=None):
    from PIL import Image, ImageDraw, ImageFont
    BG=(27,29,43)
    F=lambda s:ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSerif-Bold.ttf',s)
    S=lambda s:ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf',s)
    def stamp(img,rows,col,x,y,k):  # k = px per 14-grid cell
        ink=tuple(int(c*0.3) for c in col); d=ImageDraw.Draw(img)
        for sh,c in ((1,ink),(0,col)):
            for j,r in enumerate(rows):
                for i,ch in enumerate(r):
                    if ch=='X':
                        for dy in (0,1):
                            for dx in (0,1):
                                X=x+(i*2+dx)*k+sh*k; Y=y+(j*2+dy)*k+sh*k
                                d.rectangle([X,Y,X+k-1,Y+k-1],fill=c)
    ex=list(load_existing(rs)) if rs else []
    exmap={g['code']:g for g in ex}
    # which existing glyphs sit next to the new ones: attributes, skills, arrows for scale and weight
    ref=[exmap[c] for c in ('E010','E003','E050','E053','E055','E066','E014','E025') if c in exmap]
    W=1500; cw=180; cols=(W-40)//cw
    rows_n=(len(gs)+cols-1)//cols
    H=130+ (150 if ref else 0)+rows_n*(112+14*3+80)+60
    img=Image.new('RGB',(W,H),BG); d=ImageDraw.Draw(img)
    d.text((20,16),'New glyphs, drawn the way the game draws them (7x7 design, 14x14 font grid, one colour, hard drop shadow)',font=F(18),fill=(255,230,170))
    y=60
    if ref:
        d.text((20,y),'Existing set for comparison (same renderer, 8x)',font=F(14),fill=(200,200,210)); y+=26
        for i,g in enumerate(ref):
            stamp(img,g['rows'],CHAT['white'] if i%2 else CHAT['aqua'],24+i*190,y,8)
            d.text((24+i*190,y+122),g['code']+' '+g['name'].replace('_',' '),font=S(11),fill=(150,150,170))
        y+=160
    d.text((20,y),'New proposals: 8x, then 1x / 2x / 3x as in game, code, colour, where used',font=F(14),fill=(200,200,210)); y+=28
    for n,g in enumerate(gs):
        cx=20+(n%cols)*cw; cy=y+(n//cols)*(112+3*14+78)
        col=CHAT[g['colour']]
        stamp(img,g['rows'],col,cx,cy,8)
        stamp(img,g['rows'],col,cx,cy+122,1)
        stamp(img,g['rows'],col,cx+34,cy+122,2)
        stamp(img,g['rows'],col,cx+84,cy+122,3)
        d.text((cx,cy+166),g['code']+' '+g['name'].replace('_',' '),font=S(11),fill=(230,230,240))
        d.text((cx,cy+181),g['colour'],font=S(10),fill=tuple(int(c*0.8+40*0.2) for c in col))
        d.text((cx,cy+194),g['uses'][:26],font=S(9),fill=(130,130,150))
    img.save(out)

if __name__=='__main__':
    cmd=sys.argv[1]; gs=parse(sys.argv[2])
    if cmd=='check': sys.exit(0 if check(gs) else 1)
    elif cmd=='rust': rust(gs)
    elif cmd=='json': js(gs)
    elif cmd=='sheet': sheet(gs,sys.argv[3],sys.argv[4] if len(sys.argv)>4 else None)
