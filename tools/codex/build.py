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
glyphs=[{'c':g['code'],'n':g['name'],'p':gpath(g['rows']),'u':g['uses']} for g in d['glyphs']]
items=[]
for i in d['items']:
    blk=i['form']=='Block'
    ic=render.render(i['pieces'],72,0.785 if blk else 0.35,0.52 if blk else 0.2)
    big=None
    if i['cat'] in('Tools','Equipment') or (i['cat']=='Materials' and not blk):
        big=None
    # compact pieces for spinning showcase (gear + materials only)
    pcs=None
    if not blk and len(i['pieces'])<400:
        cols=sorted(set(p[6] for p in i['pieces']))
        pcs={'c':cols,'b':[[round(v*64) for v in p[:6]]+[cols.index(p[6]),p[7]] for p in i['pieces']]}
    items.append({'id':i['id'],'n':i['name'],'cat':i['cat'],'r':i['rarity'],'form':i['form'],'glow':i['glow'],'ic':ic,'big':big,'pc':pcs,'tip':i['tip']})
data={'palette':d['palette'],'rarities':d['rarities'],'stats':d['stats'],'sets':d['sets'],'glyphs':glyphs,'items':items,'loreNav':nav}
atlas=Image.new('RGBA',(17*72,17*72),(0,0,0,0))
for k,it in enumerate(items):
    u=it['ic']
    if u:
        im=Image.open(io.BytesIO(base64.b64decode(u.split(',')[1])))
        atlas.paste(im,((k%17)*72,(k//17)*72))
    it['ic']=k
bb=io.BytesIO();atlas.save(bb,'WEBP',quality=92,method=6)
data['atlas']='data:image/webp;base64,'+base64.b64encode(bb.getvalue()).decode()
tpl=open(__import__('os').path.join(__import__('os').path.dirname(__file__),'template.html'),encoding='utf8').read()
html=tpl.replace('/*DATA*/',json.dumps(data,separators=(',',':')).replace('</','<\\/')).replace('<!--LORE-->',lore_body)
open('index.html','w',encoding='utf8').write(html)
print(len(html))
