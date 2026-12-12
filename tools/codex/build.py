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
glyphs=[{'c':g['code'],'n':g['name'],'u':g['uses']} for g in d['glyphs']]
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
data={'stamp':stamp,'palette':d['palette'],'rarities':d['rarities'],'stats':d['stats'],'sets':d['sets'],'glyphs':glyphs,'items':items,'loreNav':nav}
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
    glyf={}; pen=TTGlyphPen(None); glyf['.notdef']=pen.glyph()
    for g in gs:
        pen=TTGlyphPen(None)
        for y,r in enumerate(g['rows']):
            x=0
            while x<14:
                if r[x]=='X':
                    s=x
                    while x<14 and r[x]=='X': x+=1
                    t=(12-y)*100+100; u=t-100
                    pen.moveTo((s*100,t)); pen.lineTo((x*100,t)); pen.lineTo((x*100,u)); pen.lineTo((s*100,u)); pen.closePath()
                else: x+=1
        glyf['g'+g['code']]=pen.glyph()
    fb.setupGlyf(glyf); fb.setupHorizontalMetrics({n:(1400,0) for n in names})
    fb.setupHorizontalHeader(ascent=1200,descent=-200)
    fb.setupNameTable({'familyName':'OrvaleIcons','styleName':'Regular'}); fb.setupOS2(sTypoAscender=1200,sTypoDescender=-200,usWinAscent=1200,usWinDescent=200); fb.setupPost()
    fb.font.flavor='woff2'; bb=io.BytesIO(); fb.font.save(bb)
    return base64.b64encode(bb.getvalue()).decode()
font=make_font(d['glyphs'])
tpl=open(__import__('os').path.join(__import__('os').path.dirname(__file__),'template.html'),encoding='utf8').read()
atl=data.pop('atlas')
html=tpl.replace('/*FONT*/',font).replace('/*ATLAS*/',atl).replace('i.ic%AN',f'i.ic%{AN}').replace('i.ic/AN',f'i.ic/{AN}').replace('1700% 1700%',f'{AN*100}% {AN*100}%').replace('*100%/16)',f'*100%/{AN-1})').replace('/*DATA*/',json.dumps(data,separators=(',',':')).replace('</','<\\/')).replace('<!--LORE-->',lore_body)
open('index.html','w',encoding='utf8').write(html)
print(len(html))
