import json, re, sys, render, io, base64
from PIL import Image
d=json.load(open(sys.argv[1]))
lore=open(__import__('os').path.join(__import__('os').path.dirname(__file__),'lore_src.html'),encoding='utf8').read()
# Lore: sections + the callout, plus its nav labels
m=re.search(r'(<div class="callout">.*?)<div class="foot">',lore,re.S); lore_body=m.group(1)
nav=re.findall(r'<a href="#(\w+)"><i>(\w+)</i>([^<]+)</a>',lore)
# Glyph svg paths (run-length rects)
def gpath(rows):
    out=[]
    for y,r in enumerate(rows):
        x=0
        while x<14:
            if r[x]=='X':
                s=x
                while x<14 and r[x]=='X': x+=1
                out.append(f'M{s} {y}h{x-s}v1h-{x-s}z')
            else: x+=1
    return ''.join(out)
# Code scan: every other place the game names a glyph code, with the colour drawn beside it, so new uses
# show up on the next refresh without touching codexdump. Files codexdump already reads are skipped.
import os, pathlib
ROOT=pathlib.Path(__file__).resolve().parents[2]
CHAT={p['name'].replace(' ',''):p['hex'] for p in d['palette']}
SKIP={'glyphs.rs','codexdump.rs','glyphs14.rs','stats.rs','talisman.rs','talisman_forge.rs'}
found={}
for base in ('crates/orvale_game/src','crates/orvale_core/src'):
    for f in sorted((ROOT/base).rglob('*.rs')):
        if f.name in SKIP or 'tests' in f.parts: continue
        L=f.read_text(encoding='utf8').splitlines()
        fn=None
        for n,line in enumerate(L):
            m=re.match(r'\s*(?:pub(?:\([^)]*\))?\s+)?fn\s+(\w+)',line)
            if m: fn=m.group(1)
            for code in re.findall(r'"(E0[0-9A-F]{2})"',line):
                if line.strip().startswith('//'): continue
                col=None
                for k in sorted(range(max(0,n-6),min(len(L),n+7)),key=lambda k:abs(k-n)):
                    t=L[k]
                    m2=re.search(r'Chat::(\w+)',t)
                    if m2 and m2.group(1) in CHAT: col=CHAT[m2.group(1)];break
                    m3=re.search(r'\[\s*0x([0-9A-Fa-f]{2}),\s*0x([0-9A-Fa-f]{2}),\s*0x([0-9A-Fa-f]{2})\s*\]',t)
                    if m3: col='#'+''.join(x.upper() for x in m3.groups());break
                NAMES={'hud_tip':'Item tooltip','block_info':'Block info panel','tier_card':'Unlock card','book':'Hearthbook'}
                where=NAMES.get(f.stem,f.stem.replace('_',' ').capitalize())
                found.setdefault(code,[]).append({'w':where,'c':col})
def uses_of(g):
    u=list(g['uses'])
    for x in found.get(g['code'],[]):
        if x not in u: u.append(x)
    return u
glyphs=[{'c':g['code'],'n':g['name'],'u':uses_of(g)} for g in d['glyphs']]
items=[]
for i in d['items']:
    blk=i['form']=='Block'
    ic=render.render(i['pieces'],96,0.785 if blk else 0.35,0.52 if blk else 0.2)
    big=None
    if i['cat'] in('Tools','Equipment') or (i['cat']=='Materials' and not blk):
        big=None
    # compact pieces for spinning showcase (gear + materials only)
    pcs=None
    if not blk and len(i['pieces'])<6000:
        cols=sorted(set(p[6] for p in i['pieces']))
        raw=bytes(((round(v*64))&255) for p in i['pieces'] for v in p[:6]) ; ci=bytes(((cols.index(p[6])&127)|(128 if p[7] else 0)) for p in i['pieces'])
        pcs={'c':cols,'b':base64.b64encode(raw).decode(),'k':base64.b64encode(ci).decode()}
    items.append({'id':i['id'],'n':i['name'],'cat':i['cat'],'r':i['rarity'],'form':i['form'],'glow':i['glow'],'ic':ic,'big':big,'pc':pcs,'tip':i['tip']})
miss=[i['n'] for i in items if not i['ic']]+[i['n']+' (model)' for i in items if i['form']!='Block' and not i['pc']]
if miss: sys.exit('codex: items without icon or model: '+', '.join(miss))
import os, datetime, math
stamp={'commit':os.environ.get('CODEX_COMMIT','local'),'date':datetime.date.today().isoformat()}
data={'stamp':stamp,'palette':d['palette'],'rarities':d['rarities'],'stats':d['stats'],'sets':d['sets'],'glyphs':glyphs,'items':items,'loreNav':nav,**{k:d[k] for k in ('enchants','prefixes','talismans','equipment','companions','demos')}}
AN=max(1,math.ceil(math.sqrt(len(items))));T=96
atlas=Image.new('RGBA',(AN*T,AN*T),(0,0,0,0))
for k,it in enumerate(items):
    u=it['ic']
    if u:
        im=Image.open(io.BytesIO(base64.b64decode(u.split(',')[1])))
        atlas.paste(im,((k%AN)*T,(k//AN)*T))
    it['ic']=k
bb=io.BytesIO();atlas.save(bb,'WEBP',quality=92,method=6)
data['atlas']='data:image/webp;base64,'+base64.b64encode(bb.getvalue()).decode()
from fontTools.fontBuilder import FontBuilder
from fontTools.pens.ttGlyphPen import TTGlyphPen
def make_font(gs):
    names=['.notdef']+['g'+g['code'] for g in gs]
    fb=FontBuilder(1400,isTTF=True); fb.setupGlyphOrder(names)
    fb.setupCharacterMap({int(g['code'],16):'g'+g['code'] for g in gs})
    glyf={}; pen=TTGlyphPen(None); glyf['.notdef']=pen.glyph(); left={'.notdef':0}
    for g in gs:
        # the game centres an icon by its ink, a browser centres the cell: move the ink to the middle of the cell
        xs=[x for r in g['rows'] for x in range(14) if r[x]=='X'] or [0,13]; ys=[y for y,r in enumerate(g['rows']) if 'X' in r] or [0,13]
        dx=(1400-(min(xs)+max(xs)+1)*100)//2; dy=500-(2500-(min(ys)+max(ys))*100)//2-50
        left['g'+g['code']]=min(xs)*100+dx
        pen=TTGlyphPen(None)
        for y,r in enumerate(g['rows']):
            x=0
            while x<14:
                if r[x]=='X':
                    s=x
                    while x<14 and r[x]=='X': x+=1
                    t=(12-y)*100+100+dy; u=t-100
                    pen.moveTo((s*100+dx,t)); pen.lineTo((x*100+dx,t)); pen.lineTo((x*100+dx,u)); pen.lineTo((s*100+dx,u)); pen.closePath()
                else: x+=1
        glyf['g'+g['code']]=pen.glyph()
    fb.setupGlyf(glyf); fb.setupHorizontalMetrics({n:(1400,left[n]) for n in names})
    fb.setupHorizontalHeader(ascent=1200,descent=-200)
    fb.setupNameTable({'familyName':'OrvaleIcons','styleName':'Regular'}); fb.setupOS2(sTypoAscender=1200,sTypoDescender=-200,usWinAscent=1200,usWinDescent=200); fb.setupPost()
    fb.font.flavor='woff2'; bb=io.BytesIO(); fb.font.save(bb)
    return base64.b64encode(bb.getvalue()).decode()
font=make_font(d['glyphs'])
tpl=open(__import__('os').path.join(__import__('os').path.dirname(__file__),'template.html'),encoding='utf8').read()
atl=data.pop('atlas')
html=tpl.replace('/*FONT*/',font).replace('/*ATLAS*/',atl).replace('i.ic%AN',f'i.ic%{AN}').replace('i.ic/AN',f'i.ic/{AN}').replace('1700% 1700%',f'{AN*100}% {AN*100}%').replace('*100%/16)',f'*100%/{AN-1})').replace('/*DATA*/',json.dumps(data,separators=(',',':')).replace('</','<\\/')).replace('<!--LORE-->',lore_body)
# the brand kit and the site's own mountain picture, so the Codex and the website cannot drift apart
def uri(path,kind): return f'data:{kind};base64,'+base64.b64encode((ROOT/path).read_bytes()).decode()
for mark,path,kind in (('/*LOCKUP*/','brand/logo/orvale-lockup-horizontal.svg','image/svg+xml'),('/*TITLE*/','brand/logo/orvale-title-small.svg','image/svg+xml'),('/*ICON*/','brand/icon/png/orvale-icon-64.png','image/png'),('/*BANNER*/','site/img/hero-gold.webp','image/webp')): html=html.replace(mark,uri(path,kind))
open('index.html','w',encoding='utf8').write(html)
print(len(html))
