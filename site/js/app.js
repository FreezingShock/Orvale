/* ORVALE WEBSITE ENGINE. No build step and no libraries.
   1 helpers and lookups   2 the game's own tooltip   3 shortcodes and auto tables   4 pages
   5 router                6 tooltips                 7 search, lightbox, toast      8 page behaviour
   Content lives in content.js. You should rarely need to touch this file. */
{
/* ---------- 1. helpers and lookups ---------- */
const D=window.ORVALE,V=window.VERSIONS,A=window.ARTICLES,CATS=window.CATS,B=window.BIOMES,S=window.SKILLS;
const $=(s,r=document)=>r.querySelector(s),$$=(s,r=document)=>[...r.querySelectorAll(s)];
const esc=s=>String(s).replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const calm=matchMedia('(prefers-reduced-motion:reduce)').matches,touch=()=>matchMedia('(hover:none)').matches;
const by=(l,k)=>Object.fromEntries(l.map(x=>[x[k],x]));
const IT=by(D.items,'id'),ST=by(D.stats,'key'),ART=by(A,'id'),BIO=by(B,'id'),SK=by(S,'id'),COD=by(window.CODEX,'id'),PAL=by(D.palette,'code'),RAR=by(D.rarities,'name');
const RORD=D.rarities.map(r=>r.name),rc=n=>RAR[n]?RAR[n].hex:'#FFFFFF';
const item=k=>IT[k]||IT['orvale:'+k];
const slug=i=>i.id.replace('orvale:','');
const cap=s=>s.charAt(0).toUpperCase()+s.slice(1);
const num=n=>n.toLocaleString('en');
const fmt=v=>String(Math.round(v*10)/10),sign=v=>(v>=0?'+':'')+fmt(v);
const lum=h=>{const n=parseInt(h.slice(1),16);return .3*(n>>16&255)+.59*(n>>8&255)+.11*(n&255)};
/* dark colours are lifted for text, exactly as the game's tooltips do */
const tx=h=>{if(lum(h)>110)return h;const n=parseInt(h.slice(1),16);return'#'+[n>>16&255,n>>8&255,n&255].map(v=>Math.round(v+(255-v)*.4).toString(16).padStart(2,'0')).join('')};
const gi=(c,col='currentColor',cls='')=>`<i class="gi ${cls}" style="color:${col}" aria-hidden="true">&#x${c};</i>`;
const ico=i=>i?`<i class="ico" style="background-image:url(assets/items/${i.ic/100|0}.webp);--x:${i.ic%10};--y:${(i.ic%100)/10|0}" aria-hidden="true"></i>`:'';
const img=(n,alt='',x='')=>`<img src="img/${n}.webp" alt="${esc(alt)}" ${x||'loading="lazy"'}>`;
const MAG=$('.sbtn svg').outerHTML;
const field=(id,ph,v='')=>`<label class="bv fld">${MAG}<input class="field" id="${id}" type="search" placeholder="${ph}" aria-label="${ph}" value="${esc(v)}" autocomplete="off"></label>`;
const slot=(i,n,cls='')=>i?`<a class="slot ${cls}" style="--c:${rc(i.r)}" href="#item-${slug(i)}" data-it="${i.id}" aria-label="${esc(i.n)}${n>1?', '+n:''}"><i class="rc"></i>${ico(i)}${n>1?`<u>${n}</u>`:''}</a>`:`<span class="slot nil"></span>`;
const THEME={Kelp:'#00AAAA',Timber:'#00AA00',Forge:'#AA0000',Dusk:'#AA00AA',Sunbrass:'#FFAA00',Steel:'#AAAAAA',Azure:'#5555FF',Verdant:'#55FF55',Rime:'#55FFFF',Ember:'#FF5555',Amethyst:'#FF55FF',Citrine:'#FFFF55',Pearl:'#FFFFFF'};
const vc=v=>tx(THEME[v.name]||'#D9A94F');
V.forEach(v=>v.ch.forEach(c=>c[0]=c[0].replace(/\s*\[(minor|major)\]\s*/gi,' ').trim()));
const MON=['Jan','Feb','Mar','Apr','May','Jun','Jul','Aug','Sep','Oct','Nov','Dec'];
const date=d=>{const[y,m,k]=d.split('-');return`${+k} ${MON[m-1]} ${y}`};
const STAT={live:['In the game','#55FF55','You can use this in the current version.'],part:['Partly in','#FFFF55','Some of this works today. The page says which part.'],plan:['Planned','#9FB4FF','Not in the game yet. Details may change.']};

/* the game's own survey of each biome and table of creatures (wikidump) */
const W=D.world,WB=by(W.biomes,'name'),MOB=by(W.creatures,'key');
B.forEach(b=>{b.w=WB[b.n];b.c=b.w.hex});
A.forEach(a=>{const m=a.mob&&MOB[a.mob];if(m){a.w=m;a.g=m.glyph;a.c=m.hex}});
const pc=v=>v>=.1||!v?Math.round(v*100)+'%':v>=.01?Math.round(v*1000)/10+'%':'&lt;1%';
const biomeOf=w=>B.find(b=>b.w==w);

/* ---------- 2. the game's own tooltip, ported from the Codex ---------- */
const dv=t=>`<div class="dv"><i></i><b></b>${t?`<span>${t}</span><b></b>`:''}<i></i></div>`;
function statRow(key,val,parts,pre=''){const s=ST[key];if(!s)return'';const c=tx(s.hex);
 const bk=parts&&parts.length>1?` <span class="bk">(${parts.map(p=>sign(p[2])+' '+esc(p[3])).join(', ')})</span>`:'';
 return`<div class="sr" data-st="${key}">${pre}${gi(s.icon,s.hex)}<span class="k" style="color:${c}">${esc(s.name)}</span><span class="d"></span><span class="v" style="color:${c}">${sign(val)}</span>${bk}</div>`}
function chat(t){let o='',col='#AAAAAA',bold=false;t.split(/(&[0-9a-fA-FlLrR])/).forEach(g=>{const m=g.match(/^&(.)$/);if(m){const k=m[1].toLowerCase();if(k=='l')bold=true;else if(k=='r'){bold=false;col='#AAAAAA'}else col=PAL[k]?PAL[k].hex:col}else if(g)o+=`<span style="color:${tx(col)}${bold?';font-weight:600':''}">${esc(g)}</span>`});return o}
function blk(b){const k=b.c?`--k:${b.c}`:'';switch(b.k){
 case'title':return`<div class="dv" style="color:${b.c}"><i style="background:linear-gradient(90deg,transparent,${b.c})"></i><b style="background:${b.c}"></b><span>${esc(b.t)}</span><b style="background:${b.c}"></b><i style="background:linear-gradient(270deg,transparent,${b.c})"></i></div>`;
 case'text':return`<div class="tb">${chat(b.t)}</div>`;
 case'plate':return`<div class="plt" style="${k}">${esc(b.t)}</div>`;
 case'progress':return`<div class="plt" style="${k}">${esc(b.t)}</div><div class="bar" style="${k}"><i style="width:${b.need?Math.min(100,b.have/b.need*100):100}%"></i><span>${b.have} / ${b.need}</span></div>`;
 case'bar':return`<div class="bar" style="${k}"><i style="width:${b.f*100}%"></i><span>${esc(b.t)}</span></div>`;
 case'cells':return`<div class="cells">${b.cells.map(c=>`<div style="--k:${c.c}">${esc(c.l)}<b>${gi(c.g,c.c)} ${esc(c.v)}</b></div>`).join('')}</div>`;
 case'pips':return`<div class="pips" style="${k}">${Array.from({length:b.n},(_,i)=>`<i class="${i<b.on?'on':''}"></i>`).join('')}${b.t?`<span>${esc(b.t)}</span>`:''}</div>`;
 case'chips':return`<div class="chp">${b.chips.map(c=>`<span class="${c.dim?'dim':''}" style="--k:${c.c}">${c.g?gi(c.g,c.c)+' ':''}${esc(c.t)}</span>`).join('')}</div>`;
 case'hint':return`<div class="tb h">${b.key?`<kbd>${esc(b.key)}</kbd> `:''}${esc(b.t)}</div>`;
 case'swatches':return`<div class="sw">${b.cs.map((c,i)=>`<i class="${i==b.me?'me':''}" style="background:${c}"></i>`).join('')}</div>`;
 case'tier':return`<div class="tier${b.on?'':' off'}" style="${k}"><b>${esc(b.l)}</b>${b.g?gi(b.g,b.c):''}<span>${chat(b.t)}</span></div>`}return''}
const kind=i=>i.tip&&i.tip.footer?i.tip.footer.split(' ').slice(1).join(' '):i.cat.toUpperCase();
const stars=r=>({Legendary:1,Mythic:2,Divine:3}[r]||0);
function tipHTML(it){const t=Object.assign({name:it.n,lines:[],stats:[],parts:[],tags:[],top:[],blocks:[],tiers:[],max:[],ench:[],gems:[]},it.tip),c=rc(it.r),st=stars(it.r);
 let h=`<div class="gt" style="--c:${c};--t:${tx(c)}"><div><div class="hd"><div class="pv">${ico(it)}</div><div><div class="nm">${esc(t.name)}</div><div class="pl"><span class="rp">${it.r.toUpperCase()}${st?' +'+'★'.repeat(st):''}</span><span>${esc(kind(it))}</span></div></div></div>`;
 t.top.forEach(b=>h+=blk(b));
 if(t.stats.length){h+=dv();t.stats.forEach(([k,v])=>{const m=t.max.find(z=>z[0]==k);h+=statRow(k,v,t.parts.filter(p=>p[0]==k)).replace(/<\/div>$/,m?`<span class="mx">[max ${sign(m[1])}]</span></div>`:'</div>')})}
 if(t.ench.length)h+=`<div class="en">${t.ench.map(e=>`<span class="${e.b?'g':''}" style="color:${e.c}">${esc(e.n)} <span class="badge" style="--k:${rc(e.r)}">${esc(e.l)}</span></span>`).join('')}</div>`;
 if(t.lines.length){if(!t.stats.length)h+=dv();t.lines.forEach(l=>h+=`<div class="ln">${chat(l.includes('&')?l:'&7'+l)}</div>`)}
 t.blocks.forEach(b=>h+=blk(b));
 if(t.tiers.length)t.tiers.forEach(b=>h+=blk(b));
 else if(t.set){const s=D.sets.find(z=>z.key==t.set);if(s)h+=dv('Set · '+esc(s.name))+setRows(s)}
 if(t.ab){const a=t.ab,ic=a.icon||['E002','#FFAA00'];h+=dv('Ability')+`<div class="ab"><div class="an">${gi(ic[0],ic[1])} ${esc(a.name)}<em>${esc(a.trigger)}</em></div><p>${chat(a.text)}</p><div class="meta">${[[a.dmg,'E00D','#FF5555',''],[a.cd,'E020','#55FF55','s'],[a.cost,'E017','#55FFFF','']].filter(x=>x[0]).map(x=>gi(x[1],x[2])+`<span class="num" style="color:${x[2]}">${fmt(x[0])}${x[3]}</span>`).join('')}</div></div>`}
 if(t.gems.length)h+=dv('Sockets')+`<div class="gems">${t.gems.map(g=>`<i style="${g?`background:${g};border-color:${g};box-shadow:0 0 6px ${g}`:''}"></i>`).join('')}</div>`;
 if(t.lore)h+=`<div class="lore">“${esc(t.lore)}”</div>`;
 if(t.tags.length)h+=`<div class="tg">${t.tags.map(z=>`<span>${esc(z)}</span>`).join('')}</div>`;
 return h+['top:-3px;left:-3px','top:-3px;right:-3px','bottom:-3px;left:-3px','bottom:-3px;right:-3px'].map(p=>`<span class="orn" style="${p}"></span>`).join('')+'</div></div>'}
const setRows=s=>s.rows.map(r=>statRow(r.stat,r.amount,null,`<span class="k" style="color:#FFAA00">(${r.pieces}/4)</span>`)).join('');

/* ---------- 3. pages lookup, shortcodes, auto tables ---------- */
/* one resolver for every link on the site: articles, biomes, skills, stats, codex volumes */
function page(id){
 if(ART[id]){const a=ART[id];return{id,t:a.t,g:a.g,c:tx(a.c),img:a.img,s:a.sum,k:CATS[a.cat].t,st:a.st,cat:a.cat}}
 if(BIO[id]){const b=BIO[id];return{id,t:b.n,g:'E05D',c:b.c,img:b.id,s:b.d,k:'Biome',st:'live',cat:'world'}}
 if(SK[id]){const s=SK[id];return{id,t:s.n,g:s.g,c:s.c,s:s.d,k:'Skill',st:id=='carpentry'?'plan':'live',cat:'skills'}}
 if(id.startsWith('stat-')&&ST[id.slice(5)]){const s=ST[id.slice(5)];return{id,t:s.name,g:s.icon,c:tx(s.hex),s:s.text,k:'Attribute',st:'live',cat:'gear'}}
 if(id.startsWith('cat-')&&CATS[id.slice(4)]){const c=CATS[id.slice(4)];return{id,t:c.t,g:c.g,c:c.c,s:c.d,k:'Category',img:COVER[id.slice(4)]}}
 if(COD[id])return{id,t:'Codex '+COD[id].v+': '+COD[id].t,g:'E05C',c:tx(COD[id].c),s:COD[id].s||'Sealed for now.',k:'Codex'};
 return null}
const COVER={start:'village',skills:'field',combat:'frostfall',gear:'armour',craft:'stations',world:'forest',mobs:'wild',folds:'garden'};
const wanted=new Map();
const lk=(id,label)=>{const p=page(id);if(!p){wanted.set(id,(wanted.get(id)||0)+1);return`<a class="lk want" href="#${id}" data-tt="Wanted page|Nobody has written this page yet. Links to it stay red until someone does.|#FF7A6B">${esc(label||cap(id.replace(/-/g,' ')))}</a>`}
 return`<a class="lk" href="#${id}" data-wk="${id}">${esc(label||p.t)}</a>`};
const it=(k,label)=>{const i=item(k);return i?`<a class="it" style="--c:${tx(rc(i.r))}" href="#item-${slug(i)}" data-it="${i.id}">${ico(i)}${esc(label||i.n)}</a>`:esc(k)};
const stl=(k,label)=>{const s=ST[k];return s?`<a class="stl" href="#stat-${k}" data-st="${k}" style="color:${tx(s.hex)}">${gi(s.icon,s.hex)} ${esc(label||s.name)}</a>`:esc(k)};
const md=h=>h.replace(/\[\[([^\]|]+)(?:\|([^\]]+))?\]\]/g,(_,a,b)=>lk(a,b)).replace(/\{\{stat:(\w+)\}\}/g,(_,k)=>stl(k)).replace(/\{\{([\w:]+)\}\}/g,(_,k)=>it(k));

const row=p=>`<a class="bv" style="--c:${p.c}" href="#${p.id}" data-wk="${p.id}">${gi(p.g,p.c)}<span><b>${esc(p.t)}</b><small>${esc(p.s)}</small></span></a>`;
const ing=k=>item(k[0])?slot(item(k[0]),k[1]):`<span class="slot nil" data-tt="${esc(D.recipeNames[k[0]]||k[0])}|Any item of this kind works.|#F7B45A"></span>`;
const recipe=r=>{const n=r[2].length,two=n<=4;return`<div class="rec"><div class="grid3${two?' two':''}">${Array.from({length:two?4:9},(_,i)=>r[2][i]?ing(r[2][i]):'<span class="slot nil"></span>').join('')}</div><span class="arrow" aria-label="makes"></span>${slot(item(r[0]),r[1],'out')}<small>${r[3]?'Fits the Pack grid':'Needs a Crafting Table'}<br>${r[2].map(k=>`${k[1]} ${esc((item(k[0])||{}).n||D.recipeNames[k[0]]||k[0])}`).join(', ')}</small></div>`};
const smelt=s=>`<div class="rec">${slot(item(s[0]))}<span class="arrow" aria-label="smelts into"></span>${slot(item(s[1]),1,'out')}<small>${s[2]/20} seconds</small></div>`;
const table=(h,rows)=>`<div class="scroll"><table><thead><tr>${h.map(x=>`<th>${x}</th>`).join('')}</tr></thead><tbody>${rows.map(r=>`<tr>${r.map(c=>`<td>${c}</td>`).join('')}</tr>`).join('')}</tbody></table></div>`;
const card=(c,h)=>`<article class="cd" style="--c:${c}"><div>${h}</div></article>`;
const raceCard=r=>`<article class="race" style="--c:${tx(r.c)}"><div>${gi(r.g,tx(r.c),'b')}<h3>${r.n}</h3><em>${r.l}</em>${dv()}${r.s.map(([k,v])=>statRow(k,v)).join('')}<p>${r.p}</p></div></article>`;
const meds=()=>`<div class="meds">${S.map(s=>`<a class="med" style="--c:${s.c}" href="#${s.id}" data-wk="${s.id}"><i class="ring">${gi(s.g,s.c)}</i>${s.n}</a>`).join('')}</div>`;
const famName=f=>cap(f.replace(/^(sigil|crest)_/,'').replace(/_/g,' '));
const AUTO={
 races:()=>`<div class="cards">${window.RACES.map(raceCard).join('')}</div>`,
 skills:meds,
 stats:()=>[...new Set(D.stats.map(s=>s.group))].map(g=>`<h2>${g}</h2><div class="ixr">${D.stats.filter(s=>s.group==g).map(s=>`<a class="bv" style="--c:${tx(s.hex)}" href="#stat-${s.key}" data-st="${s.key}">${gi(s.icon,s.hex)}<span><b>${esc(s.name)}</b><small>${esc(s.text)}</small></span></a>`).join('')}</div>`).join(''),
 rarity:()=>`<div class="cards">${D.rarities.map(r=>{const l=D.items.filter(i=>i.r==r.name),pick=['Tools','Armor','Equipment','Materials'].flatMap(c=>l.filter(i=>i.cat==c).slice(-2)).slice(0,4);return card(tx(r.hex),`<h3>${r.name}</h3><small>${num(l.length)} items${stars(r.name)?', '+stars(r.name)+' star'+(stars(r.name)>1?'s':''):''}</small><div class="r">${pick.map(i=>slot(i)).join('')}</div>`)}).join('')}</div>`,
 sets:()=>`<div class="cards">${[...D.sets].sort((a,b)=>a.tier-b.tier).map(s=>{const ps=['helmet','chestplate','leggings','boots'].map(p=>item(s.key+'_'+p)||D.items.find(i=>i.tip&&i.tip.set==s.key&&i.id.endsWith(p))).filter(Boolean),r=ps[0]?ps[0].r:'Common';return card(tx(rc(r)),`<h3>${esc(s.name)}</h3><small>Tier ${s.tier}, ${r}</small><div class="r">${ps.map(i=>slot(i)).join('')}</div>${setRows(s)}`)}).join('')}</div>`,
 equipment:()=>`<div class="cards">${['Necklace','Cloak','Belt','Gloves'].map((k,i)=>card('#D98BE0',`<h3>${gi('E03'+(6+i),'#D98BE0')} ${k}</h3><div class="r">${D.equipment.filter(e=>e.slot==k).map(e=>slot(item(e.key))).join('')}</div>${D.equipment.filter(e=>e.slot==k).slice(-1).map(e=>`<small>Best rank</small>${e.stats.map(x=>statRow(...x)).join('')}`).join('')}`)).join('')}</div>`,
 talismans:()=>{const f=[...new Set(D.talismans.map(t=>t.fam))],grp=[['Charms',f.filter(x=>!/^(sigil|crest)_/.test(x))],['Crests, one per skill',f.filter(x=>x.startsWith('crest_'))],['Sigils, one per attribute',f.filter(x=>x.startsWith('sigil_'))]];
  return grp.map(([t,l])=>`<h3 style="margin-top:24px">${t}</h3><div class="cards">${l.map(x=>{const m=D.talismans.filter(t=>t.fam==x).sort((a,b)=>a.rank-b.rank),top=m[m.length-1];return card(tx(rc(top.r)),`<h3>${famName(x)}</h3><small>${m.length} rank${m.length>1?'s':''}, up to ${top.r}</small><div class="r">${m.map(t=>slot(item(t.key))).join('')}</div>${top.stats.map(s=>statRow(...s)).join('')}`)}).join('')}</div>`).join('')},
 companions:()=>`<div class="cards">${D.companions.map(c=>card(tx(rc(c.r)),`<div class="r">${slot(item(c.key))}</div><h3>${esc(c.name)}</h3><small>${c.r}, levels with ${c.skill}</small>${dv('At level <span class="num">'+c.maxl+'</span>')}${c.stats.map(s=>statRow(s[0],s[2])).join('')}<p>${c.perks.map(p=>`Level ${p.l}: <b>${esc(p.n)}</b>, ${sign(p.a)} ${esc(ST[p.s]?ST[p.s].name:p.s)}`).join('<br>')}</p>`)).join('')}</div>`,
 enchants:()=>table(['Enchant','Kind','Fits','Levels','Opens at'],[...D.enchants].sort((a,b)=>a.unlock-b.unlock||a.name.localeCompare(b.name)).map(e=>{const l=e.levels[Math.min(e.max,e.levels.length)-1];return[`<span class="stl" style="color:${tx(e.c)}" data-tt="${esc(e.name)}|${esc(e.blurb)}|${tx(e.c)}|${esc(l.t)}">${esc(e.name)}</span>`,e.kind,e.fits.join(', '),e.max+(e.peak>e.max?`, ${e.peak} at the peak`:''),'Enchanting '+e.unlock]})),
 reforges:()=>table(['Prefix','Grade','What it does'],[...D.prefixes].sort((a,b)=>RORD.indexOf(a.grade)-RORD.indexOf(b.grade)||a.name.localeCompare(b.name)).map(p=>[`<b style="font-weight:400;color:${tx(rc(p.grade))}">${esc(p.name)}</b>`,p.grade,esc(p.blurb)+(p.kind.bon?'<br>'+p.kind.bon.map(b=>stl(b[0])).join(' &nbsp;'):'')])),
 levels:()=>table(['Level','Roughly','Health','Damage','Combat XP'],[1,10,25,50,75,100].map(l=>[`Lv. ${l}`,l==1?'Near spawn':num(l*30)+' blocks out',...[.04,.025,.03].map(k=>'×'+(1+k*(l-1)).toFixed(2))])),
 recipes:()=>['crafting_table','furnace','oak_bow','iron_sword','lantern','fishing_rod'].map(k=>D.recipes.find(r=>item(r[0])==item(k))).filter(Boolean).map(recipe).join(''),
 alloys:()=>D.alloys.map(a=>`<div class="rec">${a[0].map(ing).join('')}<span class="arrow" aria-label="makes"></span>${slot(item(a[1]),1,'out')}<small>${a[2]/20} seconds${a[3]?`<br>Fuel: ${it(a[3])}`:''}</small></div>`).join(''),
 smelts:()=>table(['Put in','Get','Time'],D.smelts.map(s=>[it(s[0]),it(s[1]),s[2]/20+' s'])),
 fish:()=>table(['Water','Fish','Pearl'],B.map(b=>[lk(b.id),b.w.fish.map(f=>it(f[1],f[0])).join(' '),pc(b.w.pearl)])),
 land:()=>bars([...B].filter(b=>b.w.land).sort((a,b)=>b.w.land-a.w.land).map(b=>[lk(b.id),b.w.land,b.c]))+SURVEY,
 creatures:()=>table(['Creature','Health','Damage','Combat XP','Most at home in'],A.filter(a=>a.mob).map(a=>[`${gi(a.g,tx(a.c))} ${lk(a.id)}`,a.w.health,a.w.damage||'None',a.w.xp,a.w.hostile?'Any, at night':list(homes(a.w).slice(0,1).map(x=>lk(x[0].id)))])),
 tiers:()=>`<p>Tiers come at ${list(W.tiers.map(num))} kills.</p>`,
 milestones:()=>`<p>Every five tiers in total adds +2 ${stl('Health')} and 10 Hearth XP. There are ${W.milestones}.</p>`,
 biomes:()=>`<div class="bgrid">${B.map(b=>`<a class="bcard" style="--c:${b.c}" href="#${b.id}" data-wk="${b.id}">${img(b.id,b.n)}<span>${b.n}</span></a>`).join('')}</div>`,
 seasons:()=>`<div class="quad">${[['spring','Spring','#F2A8C8'],['summer','Summer','#A3CC5E'],['autumn','Autumn','#E0843E'],['winter','Winter','#CFEAF8']].map(([k,n,c])=>`<figure class="bcard" style="--c:${c};margin:0">${img('season-'+k,'The same view in '+k)}<span>${n}</span></figure>`).join('')}</div>`,
 holds:()=>table(['Hold','Built around','Status'],window.HOLDS.slice(1).map(h=>[`<span style="color:${tx(h.c)}">${gi(h.g,h.c)} ${lk(h.a,h.n)}</span>`,h.s,h.st])),
};
/* bars of shares: [label, share, colour, words instead of the percentage] */
const bars=(l,top=Math.max(...l.map(x=>x[1])))=>`<div class="bars shr">${l.map(([t,v,c,w])=>`<div class="br" style="--c:${c}"><span>${t}</span><span class="tr"><span class="fl" data-w="${Math.max(2,v/top*100)}"></span></span><span class="v" style="color:${tx(c)}">${w||pc(v)}</span></div>`).join('')}</div>`;
const SURVEY=`<p class="src">Measured by the game itself: it grows ${W.seeds.length} worlds, walks ${num(W.reach)} blocks out from spawn in each, and counts what is there. Your seed will differ a little.</p>`;
/* a block or plant from the survey: the item when there is one, else its name */
const thing=(n,k)=>item(k)?it(k):item(k.replace('_crop',''))?it(k.replace('_crop',''),'Wild '+n.replace(' Crop','').toLowerCase()):esc(n);
const homes=m=>B.map(b=>[b,(b.w.herds.find(h=>h[0]==m.name)||[0,0])[1]]).filter(x=>x[1]).sort((a,b)=>b[1]-a[1]);
const autos=h=>h.replace(/<div data-auto="(\w+)"><\/div>/g,(m,k)=>AUTO[k]?AUTO[k]():m);

/* release notes that mention a subject, so every page writes its own history */
const HIST={'first-hour':'first quest|spawn village','controls':'keybind|rebind','commands':'command','game-modes':'creative|spectator|game mode','races':'race|dwar(f|ves)|character select','skills':'skill','attributes':'attribute','rarity':'rarity','armour':'armou?r','hearth-level':'hearth level','magic-find':'magic find','swordplay':'sword|combo|swing','sword-abilities':'ability|abilities','bows':'\\bbows?\\b|arrow','enemy-levels':'enemy level|nameplate','smelting':'furnace|smelt|alloy','crops':'crop|wheat|barley|carrot|potato|corn','stations':'station|furnace|anvil|workbench','building':'stairs|slab|door|glass|candle|banner|sign','biomes':'biome','spawn-village':'village|plaza','water':'river|water|sea\\b','weather':'weather|rain|storm|snow','villagers':'villager|trade','beds':'\\bbeds?\\b','deer':'\\bdeer','fox':'\\bfox','pig':'\\bpigs?\\b','chicken':'chicken','hare':'\\bhares?\\b','thinways':'portal|hemwheel|thinway|dimension','ondras-garden':'garden','reforging':'reforg|prefix','experience':'\\bxp\\b|experience'};
function history(re,max=8){const o=[];for(const v of V)for(const c of v.ch)if(re.test(c[0])&&o.length<max)o.push([v,c]);return o}
const histHTML=l=>l.length?`<h2>History</h2><ul class="hist">${l.map(([v,c])=>`<li><b><a href="#${v.v}">${v.v}</a></b><span>${esc(c[0])}</span></li>`).join('')}</ul>`:'';
const rex=s=>new RegExp(s,'i');

/* ---------- 4. pages ---------- */
const st=k=>{const s=STAT[k];return`<span class="st" style="--c:${s[1]}" data-tt="${s[0]}|${s[2]}|${s[1]}">${s[0]}</span>`};
const head=(t,s,im,x='')=>`<section class="head">${im?img(im,'','fetchpriority="high"'):''}<div><h1 class="big">${t}</h1><p class="lede">${s}</p>${x}</div></section>`;
/* a head whose title takes the page's own colour, in the pixel font */
const hue=h=>h.replace('class="head"','class="head hue"');
const box=(c,t,rows,im)=>`<aside class="inf" style="--c:${c}"><div>${im||''}<h3>${esc(t)}</h3><dl>${rows.map(r=>`<div><dt>${r[0]}</dt><dd>${r[1]}</dd></div>`).join('')}</dl></div></aside>`;
const crumb=(...l)=>`<nav class="crumb" aria-label="Breadcrumb"><a href="#wiki">Wiki</a>${l.map(x=>`<a href="#${x[0]}">${esc(x[1])}</a>`).join('')}</nav>`;
function side(cat,id){return`<aside class="side"><button class="bv sidebtn">${gi('E05C')} Browse the wiki</button><details open style="border:0"><summary style="display:none"></summary><a style="padding-left:0" href="#wiki">Wiki home</a><a style="padding-left:0" href="#index"${id=='index'?' class="on"':''}>Mechanics A to Z</a><a style="padding-left:0" href="#items"${id=='items'?' class="on"':''}>All ${num(D.items.length)} items</a></details>${Object.entries(CATS).map(([k,c])=>`<details${k==cat?' open':''}><summary>${gi(c.g,c.c)}${c.t}</summary>${(k=='skills'?S.map(s=>[s.id,s.n]):[]).concat(A.filter(a=>a.cat==k&&!SK[a.id]).map(a=>[a.id,a.t])).map(([i,t])=>`<a href="#${i}"${i==id?' class="on"':''}>${t}</a>`).join('')}</details>`).join('')}</aside>`}
const nbox=(t,ids,on)=>`<nav class="nbox" aria-label="${esc(t)}"><h2>${esc(t)}</h2><div>${ids.map(i=>`<a href="#${i[0]}"${i[0]==on?' class="on" aria-current="page"':''}>${esc(i[1])}</a>`).join(' ')}</div></nav>`;
const wk=(cat,id,h)=>`<div class="wrap wk">${side(cat,id)}<article>${h}</article></div>`;
const artHead=(p,cr)=>`${cr}<div class="art-h">${gi(p.g,p.c)}<h1>${esc(p.t)}</h1>${p.st?st(p.st):''}</div><p class="sum">${esc(p.s)}</p>`;

const P={};
P.home=()=>{const v=V[0],row1=D.items.filter(i=>i.cat=='Tools'||i.cat=='Armor').filter((_,i)=>i%4==0).slice(0,24),row2=D.items.filter(i=>i.cat=='Food'||i.cat=='Equipment'||i.cat=='Materials').filter((_,i)=>i%9==0).slice(0,24);
 const riv=l=>`<div class="river"><div>${(l.map(i=>slot(i)).join('')).repeat(2)}</div></div>`;
 const beat=(id,h,p,items,more)=>`<div class="beat"><h2>${h}</h2><p>${p}</p><div class="row">${items.map(k=>slot(item(k))).join('')}</div><a class="more" href="#${id}">${more}</a></div>`;
 return{t:'Orvale',h:`
<section class="hero"><div class="sky">${HOURS.map((h,i)=>`<img ${i==2?'src':'data-src'}="img/hero-${h[0]}.webp" alt="${i?'':'The mountains of Orvale'}" style="opacity:${i==2?1:0}"${i==2?' fetchpriority="high"':''}>`).join('')}</div>
<div class="in"><h1><img src="assets/brand/lockup-horizontal.svg" width="1000" height="360" alt="Orvale"></h1><p class="tag">Every stack of stones means someone came this way.</p><div class="acts"><a class="bv btn pri" href="#download">Download</a><a class="bv btn" href="#wiki">Open the wiki</a></div></div>
<div class="sun"><svg viewBox="0 0 620 96" aria-hidden="true"><path d="M20 84Q310 -48 600 84" fill="none" stroke="#C9C3D2" stroke-opacity=".5" stroke-width="2" stroke-dasharray="2 8"/><g class="orb"><rect x="-13" y="-13" width="26" height="26" rx="5" fill="#D9A94F"/><rect x="-7" y="-7" width="14" height="14" rx="2" fill="#FFE7A8"/></g></svg><input type="range" min="0" max="400" value="200" aria-label="Time of day"><div class="lb">${HOURS.map((h,i)=>`<button data-h="${i}">${h[1]}</button>`).join('')}</div></div></section>
<section class="band wrap"><p class="say">${'A voxel world where the light, the leaves and the *weather all move on one clock. Walk far enough and the villages thin out, the enemies get stronger, and somewhere ahead there is always *another *cairn.'.split(' ').map(w=>`<span${w[0]=='*'?' class="hot"':''}>${w.replace('*','')}</span>`).join(' ')}</p></section>
<section><div class="ctr rv wrap"><h2 class="big">Thirteen kinds of country</h2><p class="lede">Each has its own light, trees and fish. Your seed decides which one you wake up in.</p></div><div class="strip" tabindex="0" aria-label="Biomes">${B.map(b=>`<a class="bio" style="--c:${b.c}" href="#${b.id}">${img(b.id,b.n)}<div><h3>${b.n}</h3><p>${b.d}</p></div></a>`).join('')}</div><div class="pips2"><button class="bv arr" data-s="-1" aria-label="Previous biome">${gi('E060')}</button><span class="dots">${B.map(b=>`<button aria-label="${b.n}"></button>`).join('')}</span><button class="bv arr" data-s="1" aria-label="Next biome">${gi('E061')}</button></div></section>
<section class="story" style="height:520vh;margin-top:90px"><div class="pin">${['frostfall','field','fishing','plaza','enchanting'].map((n,i)=>img(n,'',i?'loading="lazy"':'class="on"')).join('')}</div><div class="beats">
${beat('swordplay','Swing first','Three-hit combos, air slams and a slide that turns into a sweep. The best three swords carry a move of their own.',['iron_sword','glow_steel_sword','rime_sword','verdant_sword'],'How combat works')}
${beat('crops','Then plant something','Till by the water, sow, and watch the rows change shape until they are ready.',['wheat','corn','carrot','wood_hoe'],'Crops and farming')}
${beat('fishing','Wait for the pull','The bobber dips, dips again, then goes under. You have 1.1 seconds.',['fishing_rod','pearl','cooked_cod'].filter(item),'Learn to fish')}
${beat('building','Leave something standing','Whole families of wood and stone, sixteen colours of glass, and banners painted from the game\'s own glyphs.',['lantern','red_banner','oak_stairs','candle'].filter(item),'Building and decor')}
${beat('enchanting','Make it yours','You choose the enchant and the level. Now and then it lands one higher.',['enchanting_table','lapis_lazuli','enchanted_book','gem_dust'],'Enchanting')}
</div></section>
<section class="band wrap"><div class="ctr rv"><h2 class="big">Seven skills</h2><p class="lede">You get better at what you do. Hover one to see what it covers.</p></div><div class="rv">${meds()}</div></section>
<section class="band" style="padding-top:0"><div class="ctr rv wrap"><h2 class="big">${num(D.items.length)} things to find</h2><p class="lede">Hover any of them. That is the real tooltip, exported from the game.</p></div><div style="margin-top:34px">${riv(row1)}${riv(row2)}</div><div class="ctr" style="margin-top:22px"><a class="more" href="#items">Browse every item</a></div></section>
<section class="band wrap" style="padding-top:0"><div class="ctr rv"><h2 class="big">Hold H, and the world folds</h2><p class="lede">The Hemwheel has eight places on it. One Hold is open today. The rest are waiting.</p></div><div class="wheel rv"><div class="core"><b></b><span></span></div>${window.HOLDS.map((h,i)=>`<a href="#${h.a}" data-hold="${i}" style="--c:${tx(h.c)};--a:${i*45}deg" aria-label="${esc(h.n)}, ${h.st}">${gi(h.g,tx(h.c))}</a>`).join('')}</div></section>
<section class="band wrap" style="padding-top:20px"><div class="ctr rv"><h2 class="big">Five peoples</h2><p class="lede">Pick one before you pick a world. Their bonuses never switch off.</p></div><div class="races rv">${window.RACES.map(raceCard).join('')}</div></section>
<section class="close">${img('garden','')}<div><h2 class="big">Go and stack some stones</h2><p class="lede" style="color:var(--cream)">Newest version: <span class="num">${v.v}</span>${v.name?', '+v.name:''}, ${date(v.d)}.</p><div class="acts" style="margin-top:26px"><a class="bv btn pri" href="#download">Download</a><a class="bv btn" href="#versions">See what changed</a></div></div></section>`,go:home}};
const HOURS=[['dawn','Dawn'],['noon','Noon'],['gold','Golden hour'],['dusk','Dusk'],['night','Night']];

P.world=()=>({t:'The world',h:head('The world','Rivers cut their own valleys, seasons turn the leaves, and storms stop at your roof.','river')+`<div class="wrap" style="padding-bottom:110px"><h2 class="sec">Biomes</h2>${AUTO.biomes()}<h2 class="sec">One view, four seasons</h2>${AUTO.seasons()}<h2 class="sec">Weather you can shelter from</h2><div class="shots">${img('storm','Rain over the plaza')}${img('snowfall','Snow on the plaza')}${img('rainbow','A rainbow after rain')}</div><h2 class="sec">Read more</h2><div class="ixr">${A.filter(a=>a.cat=='world').map(a=>row(page(a.id))).join('')}</div></div>`});

P.wiki=()=>{scanWanted();const day=Math.floor(Date.now()/864e5),pool=D.items.filter(i=>i.tip&&(i.tip.stats||i.tip.ab)&&RORD.indexOf(i.r)>2),f=pool[day%pool.length],v=V[0],soon=A.filter(a=>a.st=='plan').map(a=>page(a.id)).concat(page('carpentry'));
 return{t:'Wiki',h:head('The Orvale wiki',`${A.length} articles, ${num(D.items.length)} items and ${num(D.recipes.length)} recipes, straight from the game's own data.`,'gate',`<div class="big-s"><button class="bv" data-search>${MAG}Search items, mechanics, biomes<kbd>/</kbd></button></div>`)+`<div class="wrap" style="padding-bottom:110px"><div class="tiles">${Object.entries(CATS).map(([k,c])=>{const n=A.filter(a=>a.cat==k).length+(k=='skills'?6:k=='world'?B.length:0);return`<a class="tile" style="--c:${c.c}" href="#cat-${k}"><div>${gi(c.g,c.c)}<h3>${c.t}</h3><p>${c.d}</p><small>${n} pages</small></div></a>`}).join('')}</div>
<div class="tiles" style="grid-template-columns:repeat(auto-fit,minmax(220px,1fr));margin-top:14px">${[['index','E03A','#F7B45A','Mechanics A to Z'],['items','E05E','#55FFFF','Every item'],['codex','E05C','#FF55FF','The Codex'],['versions','E03F','#55FF55','All versions']].map(x=>`<a class="bv btn" href="#${x[0]}">${gi(x[1],x[2])}${x[3]}</a>`).join('')}</div>
<div class="cols"><section class="bv box"><h2>New in <span class="num">${v.v}</span></h2><ul>${v.ch.slice(0,7).map(c=>`<li>${esc(c[0])}</li>`).join('')}</ul><div class="ctr"><a class="more" href="#versions">All versions</a></div></section>
<section class="bv box"><h2>Item of the day</h2><a class="feat" href="#item-${slug(f)}" data-it="${f.id}">${ico(f)}<h3 style="color:${tx(rc(f.r))}">${esc(f.n)}</h3><small>${f.r} ${kind(f).toLowerCase()}</small></a><div class="ctr" style="margin-top:14px"><button class="bv btn" data-random>Random page</button></div></section>
<section class="bv box"><h2>Wanted pages</h2><ul>${[...wanted].sort((a,b)=>b[1]-a[1]).slice(0,8).map(([id])=>`<li>${lk(id)}</li>`).join('')}${soon.map(p=>`<li>${lk(p.id,p.t)}<small>Waiting on the game</small></li>`).join('')}</ul></section></div></div>`}};
/* wanted pages: every [[link]] in the content that has no page yet */
let scanned=false;function scanWanted(){if(scanned)return;scanned=true;wanted.clear();A.forEach(a=>md(a.body));(window.WANTED||[]).forEach(w=>wanted.set(w,1))}

function catPage(k){const c=CATS[k],ids=(k=='skills'?S.map(s=>s.id):[]).concat(A.filter(a=>a.cat==k&&!(k=='skills'&&SK[a.id])).map(a=>a.id));
 return{t:c.t,h:hue(head(c.t,c.d,COVER[k]))+`<div class="wrap" style="padding-bottom:110px"><div class="ixr" style="margin-top:20px">${ids.map(i=>row(page(i))).join('')}</div>${k=='world'?`<h2 class="sec">Biomes</h2>${AUTO.biomes()}`:''}${k=='mobs'?'':''}${k=='folds'?`<h2 class="sec">On the Hemwheel</h2>${AUTO.holds()}`:''}${k=='gear'?`<h2 class="sec">Attributes</h2>${AUTO.stats().replace(/<h2>/g,'<h2 class="let" style="font:400 24px var(--disp)">')}`:''}<div class="ctr" style="margin-top:50px"><a class="more" href="#wiki">Back to the wiki</a></div></div>`}}

P.index=()=>{const l=[...A.filter(a=>a.ix||a.st=='plan').map(a=>page(a.id)),...S.filter(s=>!ART[s.id]).map(s=>page(s.id))].sort((a,b)=>a.t.localeCompare(b.t));
 return{t:'Mechanics',h:head('Mechanics, A to Z','Every system in the game on one page. Hover for a preview.','field',`<div class="big-s">${field('ixq','Filter mechanics')}</div>`)+`<div class="wrap" style="padding-bottom:110px"><div class="chips" id="ixc"><button class="bv chip on" data-c="">All</button>${Object.entries(CATS).map(([k,c])=>`<button class="bv chip" data-c="${k}" style="--c:${c.c}"><i class="dot"></i>${c.t}</button>`).join('')}</div><div id="ixl"></div></div>`,
 go(){let c='';const q=$('#ixq'),draw=()=>{const s=q.value.trim().toLowerCase(),m=l.filter(p=>(!c||p.cat==c)&&(!s||(p.t+p.s).toLowerCase().includes(s))),g={};m.forEach(p=>(g[p.t[0].toUpperCase()]??=[]).push(p));$('#ixl').innerHTML=Object.entries(g).map(([k,v])=>`<h2 class="let">${k}</h2><div class="ixr">${v.map(row).join('')}</div>`).join('')||'<p class="lede">Nothing matches that. Try a shorter word.</p>'};q.oninput=draw;
  $('#ixc').onclick=e=>{const b=e.target.closest('[data-c]');if(!b)return;c=b.dataset.c;$$('.chip',$('#ixc')).forEach(x=>x.classList.toggle('on',x==b));draw()};draw()}}};

const F={c:'',r:'',q:''};
P.items=()=>({t:'Items',h:head('Every item',`All ${num(D.items.length)}, with the tooltip you see in the game.`,'stations',`<div class="big-s">${field('iq','Search items',F.q)}</div>`)+`<div class="wrap" style="padding-bottom:110px"><div class="chips" data-f="c">${['',...new Set(D.items.map(i=>i.cat))].map(c=>`<button class="bv chip${c==F.c?' on':''}" data-v="${c}">${c||'Everything'}</button>`).join('')}</div><div class="chips" data-f="r" style="margin-top:8px">${['',...RORD].map(r=>`<button class="bv chip${r==F.r?' on':''}" data-v="${r}"${r?` style="--c:${rc(r)}"`:''}>${r?'<i class="dot"></i>'+r:'Any rarity'}</button>`).join('')}</div><p class="lede" id="ic" style="font-size:16px;margin:18px auto" role="status"></p><div id="is"></div></div>`,
 go(){const box=$('#is'),groups=[...RORD].reverse().map(r=>[r,D.items.filter(i=>i.r==r).sort((a,b)=>a.ic-b.ic)]);box.innerHTML=groups.map(([r,l])=>`<section style="--c:${tx(rc(r))}"><h2 class="px">${r}<span class="num"></span></h2><div class="slots">${l.map(i=>slot(i)).join('').replace(/background-image:url\([^)]*\);/g,'')}</div></section>`).join('');
  /* an icon gets its picture a screen before it scrolls into view, so a sheet nobody reaches is never fetched */
  const near=new IntersectionObserver(es=>es.forEach(e=>{if(!e.isIntersecting)return;near.unobserve(e.target);e.target.children[1].style.backgroundImage=`url(assets/items/${IT[e.target.dataset.it].ic/100|0}.webp)`}),{rootMargin:'100% 0px'});$$('.slot',box).forEach(s=>near.observe(s));cleanup.push(()=>near.disconnect());
  const parts=$$('section',box).map((el,k)=>({el,n:$('.num',el),r:groups[k][0],l:groups[k][1],s:[...$('.slots',el).children]}));
  const draw=()=>{const q=F.q.toLowerCase().trim();let sum=0;parts.forEach(g=>{let n=0;g.l.forEach((i,k)=>{const on=(!F.c||i.cat==F.c)&&(!F.r||i.r==F.r)&&(!q||i.n.toLowerCase().includes(q));if(g.s[k].hidden==on)g.s[k].hidden=!on;n+=on});g.el.hidden=!n;g.n.textContent=n;const w=box.clientWidth,c=Math.floor((w+8)/74);g.el.style.containIntrinsicSize=`auto ${w}px auto ${Math.ceil(n/c)*((w+8)/c)+50}px`;sum+=n});$('#ic').textContent=sum?`${num(sum)} item${sum>1?'s':''}`:'Nothing matches. Clear a filter or try another word.'};
  let t;$('#iq').oninput=e=>{clearTimeout(t);t=setTimeout(()=>{F.q=e.target.value;draw()},60)};
  $$('[data-f]').forEach(g=>g.onclick=e=>{const b=e.target.closest('[data-v]');if(!b)return;F[g.dataset.f]=b.dataset.v;$$('.chip',g).forEach(x=>x.classList.toggle('on',x==b));draw()});draw()}});

const USED={};D.recipes.forEach(r=>r[2].forEach(k=>{const i=item(k[0]);if(i)(USED[i.id]??=new Set).add(r[0])}));
function itemPage(i){const rec=D.recipes.filter(r=>item(r[0])==i),sm=D.smelts.filter(s=>item(s[1])==i),al=D.alloys.filter(a=>item(a[1])==i),used=[...(USED[i.id]||[])].map(item).filter(x=>x&&x!=i),burn=D.smelts.filter(s=>item(s[0])==i),mix=D.alloys.filter(a=>a[0].some(k=>item(k[0])==i)),sts=(i.tip&&i.tip.stats)||[];
 const tal=D.talismans.find(t=>t.key==i.id),fam=tal?D.talismans.filter(t=>t.fam==tal.fam).map(t=>item(t.key)):i.tip&&i.tip.set?D.items.filter(x=>x.tip&&x.tip.set==i.tip.set):null;
 const peers=fam||D.items.filter(x=>x.cat==i.cat&&kind(x)==kind(i)&&x!=i).slice(0,24),word=i.n.replace(/[^\w\s]/g,'').toLowerCase();
 const best=k=>Math.max(...D.items.filter(x=>x.cat==i.cat&&kind(x)==kind(i)&&x.tip&&x.tip.stats).map(x=>(x.tip.stats.find(s=>s[0]==k)||[0,0])[1]));
 return{t:i.n,h:wk('',"items",`${crumb(['items','Items'])}<div class="art-h"><h1 style="color:${tx(rc(i.r))}">${esc(i.n)}</h1>${st('live')}</div><p class="sum">${i.r} ${kind(i).toLowerCase()}. ${rec.length?`Made from ${rec[0][2].map(k=>(item(k[0])||{}).n||D.recipeNames[k[0]]||k[0]).join(', ').replace(/, ([^,]*)$/,' and $1').toLowerCase()}.`:sm.length||al.length?'Made in a furnace.':FOUND[i.id]?cap(foundLine(i))+'.':''}</p>
<div class="item"><div>${tipHTML(i)}</div><div><div class="stage" style="--c:${rc(i.r)}">${ico(i)}<small></small></div></div></div><div class="body">
${sts.length?`<h2>Attributes</h2><div class="bars">${sts.map(([k,v])=>{const s=ST[k];return s?`<div class="br" style="--c:${s.hex}"><span>${stl(k)}</span><span class="tr"><span class="fl" data-w="${Math.max(3,v/best(k)*100)}"></span></span><span class="v" style="color:${tx(s.hex)}">${fmt(v)}</span></div>`:''}).join('')}</div><p style="color:var(--faint);font-size:15px;margin-top:8px">Measured against the best ${kind(i).toLowerCase()} in the game.</p>`:''}
${rec.length||sm.length||al.length?`<h2>How to make it</h2>${rec.map(recipe).join('')}${sm.map(smelt).join('')}${al.map(a=>`<div class="rec">${a[0].map(ing).join('')}<span class="arrow"></span>${slot(i,1,'out')}<small>${a[2]/20} seconds in a furnace${a[3]?`<br>Fuel: ${it(a[3])}`:''}</small></div>`).join('')}`:''}
${burn.length||mix.length?`<h2>Smelts into</h2>${burn.map(smelt).join('')}${mix.map(a=>`<div class="rec">${a[0].map(ing).join('')}<span class="arrow"></span>${slot(item(a[1]),1,'out')}<small>${a[2]/20} seconds</small></div>`).join('')}`:''}
${used.length?`<h2>Used in</h2><div class="slots">${used.slice(0,60).map(x=>slot(x)).join('')}</div>${used.length>60?`<p>and ${used.length-60} more</p>`:''}`:''}
${foundHTML(i)}
${rec.length||sm.length||al.length||used.length||FOUND[i.id]?'':'<h2>Getting it</h2><p>There is no recipe for this one, so it is found, traded for or dropped. Exact sources are not on the wiki yet.</p>'}
${word.length>4?histHTML(history(rex('\\b'+word+'s?\\b'))):''}</div>
${peers.length>1?`<div class="nbox"><h2>${fam?'Same family':cap(kind(i).toLowerCase())}</h2><div><div class="slots" style="line-height:1">${peers.map(x=>slot(x)).join('')}</div></div></div>`:''}`),go:()=>stage(i)}}

function statPage(k){const s=ST[k],p=page('stat-'+k),src=D.items.filter(i=>i.tip&&i.tip.stats).map(i=>[i,(i.tip.stats.find(x=>x[0]==k)||[0,0])[1]]).filter(x=>x[1]>0).sort((a,b)=>b[1]-a[1]),pre=D.prefixes.filter(x=>x.kind.bon&&x.kind.bon.some(b=>b[0]==k)),race=window.RACES.filter(r=>r.s.some(x=>x[0]==k)),mx=src.length?src[0][1]:1;
 return{t:s.name,h:wk('gear','attributes',artHead(p,crumb(['cat-gear',CATS.gear.t],['attributes','Attributes']))+`<div class="body">${box(p.c,s.name,[['Group',s.group],['Gear that gives it',src.length],['Reforges',pre.length],['Races',race.map(r=>r.n).join(', ')||'None']])}
${src.length?`<h2>Best sources</h2><div class="bars" style="display:flow-root">${src.slice(0,10).map(([i,v])=>`<div class="br" style="--c:${rc(i.r)};grid-template-columns:minmax(120px,190px) 1fr 52px"><span>${it(i.id)}</span><span class="tr"><span class="fl" data-w="${v/mx*100}"></span></span><span class="v" style="color:${p.c}">${fmt(v)}</span></div>`).join('')}</div>`:'<p>No item in the game gives this yet.</p>'}
${src.length>10?`<h2>Everything that gives it</h2><div class="slots">${src.map(x=>slot(x[0])).join('')}</div>`:''}
${pre.length?`<h2>Reforges</h2><p>${pre.map(x=>`<span style="color:${tx(rc(x.grade))}">${esc(x.name)}</span>`).join(', ')}. See ${lk('reforging')}.</p>`:''}</div>${nbox('Attributes',D.stats.map(x=>['stat-'+x.key,x.name]),'stat-'+k)}`)}}

function skillPage(s){const p=page(s.id),grp=D.stats.filter(x=>x.group==s.n||x.key=='Wisdom'+s.n),pets=D.companions.filter(c=>c.skill==s.n),race=window.RACES.filter(r=>r.g==s.g),more={combat:['swordplay','sword-abilities','bows','enemy-levels','bestiary'],mining:['smelting','collections','delverhold'],foraging:['building','collections','mossmere'],farming:['crops','ondras-garden','calendar'],carpentry:['building','crafting']}[s.id]||[],tal=D.talismans.filter(t=>t.fam=='crest_'+s.id);
 return{t:s.n,h:wk('skills',s.id,artHead(p,crumb(['cat-skills','Skills']))+`<div class="body">${box(s.c,s.n,[['Levels','1 to 50'],['XP attribute',ST['Wisdom'+s.n]?stl('Wisdom'+s.n):'None'],['Race that leans on it',race.map(r=>r.n).join(', ')||'None'],['Companions',pets.length||'None']])}
${s.id=='carpentry'?'<p>Carpentry has a page and an attribute, but no action in the game gives Carpentry XP yet. This page will grow when it does.</p>':''}
${more.length?`<h2>How it plays</h2><div class="ixr">${more.map(i=>row(page(i))).join('')}</div>`:''}
${grp.length?`<h2>Attributes that help</h2><p>${grp.map(g=>stl(g.key)).join(' &nbsp; ')}</p>`:''}
${pets.length?`<h2>Companions</h2><div class="slots" style="max-width:300px">${pets.map(c=>slot(item(c.key))).join('')}</div>`:''}
${tal.length?`<h2>Its crest</h2><div class="slots" style="max-width:300px">${tal.map(t=>slot(item(t.key))).join('')}</div>`:''}
${histHTML(history(rex('\\b'+s.n)))}</div>${nbox('Skills',S.map(x=>[x.id,x.n]),s.id)}`)}}

const TREE={Spruce:'spruce_log',Oak:'trunk',Birch:'birch',Maple:'maple_log',Acacia:'acacia_log',Willow:'willow_log',Palm:'palm_log','Giant Spruce':'spruce_log',Cherry:'cherry_log'};
const SKY=['Clear','Cloudy','Rain','Storm'];
function biomePage(b){const w=b.w,i=B.indexOf(b),name=esc(b.n),mob=n=>A.find(a=>a.w&&a.w.name==n),big=(l,m)=>l.filter(x=>x[2]>=m),wet=w.key=='Ocean';
 const near=l=>l.map(([n,k])=>item(k)?slot(item(k)):'').join('');
 const falls=s=>w.snow=='always'||w.snow=='winter'&&W.cold[s]>=.5?'snow':'rain';
 return{t:b.n,h:hue(head(b.n,b.d,b.id))+wk('world',b.id,`${crumb(['cat-world','World'],['biomes','Biomes'])}<div class="body">${box(b.c,b.n,[...(w.land?[['Share of land',pc(w.land)]]:[]),['Nearest to spawn',`About ${num(Math.round(w.near/10)*10)} blocks`],[wet?'Sea bed':'Ground height',`${w.low} to ${w.high}`],...(wet?[]:[['Ground with plants',pc(w.plantCover)]]),['Snow',{never:'Never',always:'All year',winter:'In winter'}[w.snow]],['Village can start here',w.spawn?'Yes':'No']],img(b.id,b.n,'class="im"'))}<p>${esc(b.p)}</p>${w.spawn?`<p>If your <span data-term="seed">seed</span> puts the spawn here, the village takes its trees and colours from it.</p>`:''}
${w.trees.length?`<h2>Trees</h2>${bars(w.trees.map(([n,v])=>[TREE[n]?it(TREE[n],n):n,v,b.c]))}`:''}
${big(w.plants,.01).length?`<h2>Plants</h2>${bars(big(w.plants,.01).slice(0,10).map(([n,k,v])=>[thing(n,k),v,b.c]))}`:''}
<h2>Blocks</h2><p>${wet?'On the sea bed':'Underfoot'}: ${list(big(w.top,.02).map(([n,k])=>thing(n,k)))}. Dig down and you reach ${list(big(w.under,.03).map(([n,k])=>thing(n,k)))}.</p>
<h2>Animals</h2>${w.herds.length?bars(w.herds.map(([n,v])=>[mob(n)?lk(mob(n).id,n):n,v,mob(n)?mob(n).c:b.c]))+`<p class="src">Out of every herd that lives here.</p>`:'<p>No herds live here.</p>'}<p>${w.small.length?`${cap(list(w.small).toLowerCase())} live here too. `:''}${wet?'':`After dark, a ${lk('zombie')} or a ${lk('skeleton')} can appear in any biome.`}</p>
<h2>In the water</h2>${bars([...w.fish.map(([n,k,v])=>[it(k,n),v*(1-w.pearl),b.c]),[it('pearl'),w.pearl,'#F2E6FF']])}
<h2>Weather</h2>${table(['Season',...SKY.slice(0,2),'Rain or snow','Storm'],W.seasons.map((s,k)=>[s,...W.climate[k].map((v,j)=>j==2?`${pc(v)} ${falls(k)}`:j==3&&falls(k)=='snow'?`${pc(v)} snowstorm`:pc(v))]))}${w.wet<1?`<p>What falls here is lighter than elsewhere, at ${pc(w.wet)} of the usual strength.</p>`:''}
${SURVEY}${histHTML(history(rex(b.n.split(' ').slice(0,2).join(' ')),6))}</div>${nbox('Biomes',B.map(x=>[x.id,x.n]),b.id)}<div class="pr2">${[B[i-1],B[i+1]].map((x,k)=>x?`<a href="#${x.id}"${k?' style="margin-left:auto"':''}><small>${k?'Next':'Previous'}</small>${x.n}</a>`:'').join('')}</div>`).replace('class="wrap wk"','class="wrap wk" style="padding-top:10px"')}}
/* the part of a creature's page that the game fills in */
const mobInfo=m=>[['Health',m.health],...(m.damage?[[m.key=='skeleton'?'Arrow damage':'Damage',m.damage]]:[]),['Combat XP',m.xp],['Top speed',m.run+' blocks a second'],...(m.skittish?[['Bolts at',m.skittish+' blocks']]:[]),...(m.hostile?[['Appears',`At night, ${W.clear} blocks or more from spawn`]]:[['Herd',W.herd.join(' to ')]]),['Most near you',m.cap]];
const many=(a,b)=>a==b?a:`${a} to ${b}`;
function mobBody(m){const h=homes(m);return`<h2>Where it lives</h2>${m.hostile?`<p>Any biome, on the surface, once it is dark. Daylight burns it. It gets stronger the further you are from spawn: see ${lk('enemy-levels')}.</p>`:bars(h.map(([b,v])=>[lk(b.id),v,b.c]))+'<p class="src">Its share of the herds in each biome.</p>'}
<h2>Drops</h2>${table(['Item','How many','Chance'],m.drops.map(([k,a,b,c,l,x])=>[it(k),many(a,b),`<span style="color:${tx(x)}">${pc(c)}</span>${l>1?`, from level ${l}`:''}`]))}
${m.fleeces.length?`<h2>Fleeces</h2>${bars(m.fleeces.map(([n,v])=>[n,v,{Cream:'#F4EBD0',Grey:'#AAAAAA',Brown:'#B07A4E',Dusk:'#8C7AE0'}[n]||'#FFFFFF']))}`:''}
${m.farm?`<h2>On the farm</h2><p>Feed it ${it(m.farm.feed)} and ${m.farm.gives=='fleece'?'its fleece grows back at once':`it leaves ${it(m.farm.gives)} behind`}. It eats again after ${m.farm.every} seconds.</p>`:''}
<h2>Bestiary</h2><p>Every kill counts toward ten tiers in the ${lk('bestiary')}. The first comes at ${W.tiers[0]} kills and the last at ${num(W.tiers[9])}.</p>`}
/* where each item turns up: grown or dug in a biome, fished from its water, dropped or given by a creature */
const FOUND={};{const put=(k,v)=>{const i=item(k)||item(k.replace('_crop',''));if(i)(FOUND[i.id]??=[]).push(v)};
 B.forEach(b=>{const w=b.w,seen=new Set;[[w.top,.02,'On the ground'],[w.plants,.005,'Growing'],[w.over,.03,'In the trees'],[w.under,.03,'Underground']].forEach(([l,m,how])=>l.forEach(([,k,v])=>{if(v>=m&&!seen.has(k)){seen.add(k);put(k,[b.id,how,v])}}));w.fish.forEach(([,k,v])=>put(k,[b.id,'Fishing',v*(1-w.pearl)]));put('pearl',[b.id,'Fishing',w.pearl])});
 A.filter(a=>a.w).forEach(a=>{a.w.drops.forEach(d=>put(d[0],[a.id,'Dropped',d[3],d[4]]));const f=a.w.farm;if(f&&f.gives!='fleece')put(f.gives,[a.id,'From feeding it'])})}
const foundLine=i=>{const l=FOUND[i.id],m=l.filter(x=>ART[x[0]]),n=l.filter(x=>BIO[x[0]]),nm=x=>x.map(y=>page(y[0]).t);return m.length&&(!n.length||m.length<=n.length)?`dropped by the ${list([...new Set(nm(m))].slice(0,3)).toLowerCase()}`:n.length>8?'found in most biomes':`found in the ${list([...n].sort((a,b)=>(b[2]||0)-(a[2]||0)).slice(0,3).map(y=>page(y[0]).t))}`};
const HOW={Fishing:'of bites',Dropped:'of kills','On the ground':'of the ground',Growing:'of its plants'};
const foundHTML=i=>{const l=FOUND[i.id];return l?`<h2>Where to find it</h2>${table(['Where','How','How often'],l.map(([id,how,v,lv])=>[lk(id),how,v==null||!HOW[how]?'':`${pc(v)} ${HOW[how]}${lv>1?`, from level ${lv}`:''}`]))}`:''};

function article(a){const p=page(a.id),same=A.filter(x=>x.cat==a.cat),i=A.indexOf(a),re=HIST[a.id]||'\\b'+a.t.split(' ')[0].replace(/s$/,'');
 return{t:a.t,h:wk(a.cat,a.id,artHead(p,crumb(['cat-'+a.cat,CATS[a.cat].t]))+`<div class="body">${box(p.c,a.t,a.w?mobInfo(a.w):(a.info||[]).map(r=>r.map(esc)),a.img?img(a.img,a.t,'class="im"'):'')}${autos(md(a.body))}${a.w?mobBody(a.w):''}${a.st=='plan'?'':histHTML(history(rex(re)))}</div>${nbox(CATS[a.cat].t,same.map(x=>[x.id,x.t]),a.id)}<div class="pr2">${[A[i-1],A[i+1]].map((x,k)=>x?`<a href="#${x.id}"><small>${k?'Next':'Previous'}</small>${x.t}</a>`:'').join('')}</div>`)}}

P.codex=()=>({t:'Codex',h:head('The Codex','What the world remembers about itself, one Fold at a time. Sealed volumes open as the game reaches them.','hero-night')+`<div class="wrap" style="padding:20px max(3vw,16px) 120px"><div class="shelf">${window.CODEX.map(c=>`<button class="vol" style="--c:${tx(c.c)}" ${c.open?`data-go="${c.id}"`:'disabled'} aria-label="Volume ${c.v}, ${c.t}${c.open?'':', sealed'}">${c.open?'':gi('E066',tx(c.c))}<b>${c.v}</b><h3>${c.t}</h3><small>${c.open?c.s:'Sealed'}</small></button>`).join('')}</div></div>`});
function tome(c){const i=window.CODEX.indexOf(c),o=window.CODEX;const nx=o[i+1],pv=o[i-1];if(!c.open)return{t:c.t,h:`<div class="wrap" style="padding-top:190px;padding-bottom:140px"><div class="tome" style="--c:${tx(c.c)}">${gi('E066',tx(c.c))}<h1 class="big" style="margin:14px 0">${c.t}</h1><p style="text-align:center">This volume is sealed. It opens when the game gets there.</p><a class="more" href="#codex">Back to the shelf</a></div></div>`};
 return{t:'Codex: '+c.t,h:`<div class="wrap" style="padding-top:150px;padding-bottom:120px"><div class="tome" style="--c:${tx(c.c)}"><span style="font:400 90px/.7 var(--num);color:var(--c)">${c.v}</span><h1 class="big" style="margin-top:18px">${c.t}</h1><p class="lede" style="margin-bottom:34px;text-align:center!important">${c.s}</p>${dv()}<div style="margin-top:34px">${c.p.map(p=>`<p class="rv">${md(p)}</p>`).join('')}</div><blockquote class="rv">${c.q}</blockquote>${dv()}<div class="pr2">${pv?`<a href="#${pv.id}"><small>Before</small>${pv.t}</a>`:''}${nx?`<a href="#${nx.id}"><small>${nx.open?'Next':'Sealed'}</small>${nx.t}</a>`:''}</div><a class="more" href="#codex">Back to the shelf</a></div></div>`}}

P.versions=(at)=>{const n=V[0],tags=window.TAGS||[],total=tags.reduce((a,t)=>a+t[1].length,0),R=window.RELEASE.repo;
 return{t:'Versions',h:`<section class="head" style="padding-bottom:20px"><div><div class="vnow" style="--c:${vc(n)}"><b>${n.v.slice(1)}</b><span>${n.name||'Latest'}, ${date(n.d)}</span></div><h1 class="big">Every version</h1><p class="lede">${V.length} releases with full notes, and all ${num(total)} tagged builds.</p><div class="big-s">${field('vq','Find a change, like fishing or doors')}</div></div></section>
<div class="wrap" style="padding-bottom:110px"><p class="lede" id="vn" role="status" style="font-size:16px"></p><div class="tl" id="tl">${V.map((v,i)=>`<section class="ver" id="${v.v}" style="--c:${vc(v)}"><details${(at?at==v.v:!i)?' open':''}><summary><b>${v.v}</b><span>${v.name||''}</span><small>${v.ch.length} changes, ${date(v.d)}</small></summary><ul>${v.ch.map(c=>`<li>${esc(c[0])}${c[1]?` <a href="${R}/pull/${c[1]}">#${c[1]}</a>`:''}</li>`).join('')}</ul></details></section>`).join('')}</div>
<h2 class="sec">All ${num(total)} builds</h2><p class="lede" style="margin:-8px auto 0">Every tag since the first one, newest first. Each opens that build's source.</p><div class="tl" style="margin-top:26px">${tags.map(([k,l])=>`<section class="ver" style="--c:var(--stroke)"><details><summary><b>${k}</b><small>${l.length} build${l.length>1?'s':''}</small></summary><div class="tagw">${l.map(t=>`<a href="${R}/tree/${t}">${t}</a>`).join('')}</div></details></section>`).join('')}</div></div>`,
 go(){const tl=$('#tl');onscroll2=()=>{const r=tl.getBoundingClientRect();tl.style.setProperty('--p',Math.max(0,Math.min(100,(innerHeight*.55-r.top)/r.height*100))+'%')};onscroll2();
  if(at&&document.getElementById(at))requestAnimationFrame(()=>document.getElementById(at).scrollIntoView());
  $('#vq').oninput=e=>{const q=e.target.value.trim().toLowerCase();let n=0,k=0;$$('.ver',tl).forEach((el,i)=>{let hit=0;$$('li',el).forEach((li,j)=>{const t=V[i].ch[j][0],a=t.toLowerCase().indexOf(q),ok=!q||a>=0;li.hidden=!ok;if(ok)hit++;li.firstChild.replaceWith&&(li.innerHTML=(q&&a>=0?esc(t.slice(0,a))+'<mark>'+esc(t.slice(a,a+q.length))+'</mark>'+esc(t.slice(a+q.length)):esc(t))+(V[i].ch[j][1]?` <a href="${R}/pull/${V[i].ch[j][1]}">#${V[i].ch[j][1]}</a>`:''))});el.hidden=!!q&&!hit;$('details',el).open=q?hit>0:!i;if(q&&hit){n+=hit;k++}});$('#vn').textContent=q?(n?`${n} change${n>1?'s':''} in ${k} version${k>1?'s':''}`:'No release note mentions that.'):''}}}};

const OS=/mac/i.test(navigator.platform||navigator.userAgent)?'mac':/linux/i.test(navigator.platform||'')&&!/Android/i.test(navigator.userAgent)?'linux':'win';
P.download=()=>{const v=V[0],R=window.RELEASE,name={win:'Windows',mac:'Mac',linux:'Linux'};const url=R[OS],BUILD=OS=='mac'?'mac':'win';
 const cmd=c=>`<div class="cmd"><code>${c}</code><button class="bv" data-copy="${esc(c)}">Copy</button></div>`;
 const steps=o=>`<ol class="path steps">${[`<b>Install two free tools.</b> ${o=='mac'?'Run this in Terminal for Git and a compiler, then get':'Get <a class="lk" href="https://git-scm.com/downloads/win">Git</a> and'} <a class="lk" href="https://rustup.rs">Rust</a>.${o=='mac'?cmd('xcode-select --install'):' If the Rust installer offers to add Microsoft\'s build tools, say yes.'}`,`<b>Fetch the game.</b> ${o=='mac'?'In Terminal':'In PowerShell'}:${cmd('git clone '+R.repo+'.git')}`,`<b>Open the launcher.</b> In the new folder, double-click <code>${o=='mac'?'Orvale.command':'Orvale.vbs'}</code>. The first start builds the game, so give it a while. After that the launcher keeps itself up to date.`].map(s=>`<li>${s}</li>`).join('')}</ol>`;
 /* What each system says the first time, because the installers are not signed with a paid certificate. */
 const first={win:['Run <code>Orvale-Windows-Setup.exe</code>. It installs for you only, with no administrator password.','If Windows shows a blue box, press <b>More info</b>, then <b>Run anyway</b>. It appears because Orvale is new and has no paid certificate.','Orvale opens, and leaves an icon on the desktop.'],
  mac:['Open <code>Orvale-Mac.pkg</code>. The Mac blocks it the first time, because Orvale has no paid certificate.','Go to <b>System Settings</b>, then <b>Privacy &amp; Security</b>, scroll down and press <b>Open Anyway</b>.','Follow the installer. It installs for you only, with no password, and Orvale opens at the end.'],
  linux:['Make <code>Orvale-Linux.AppImage</code> runnable: right-click, <b>Properties</b>, allow it to run as a program.','Keep it in a folder you own, such as Home, so it can update itself.','Double-click it.']};
 const how=o=>`<ol class="path steps">${first[o].map(s=>`<li>${s}</li>`).join('')}</ol><p class="ctr" style="margin-top:22px;text-align:center"><a class="lk" href="${R[o]}">Download for ${name[o]}</a></p>`,have=Object.keys(name).filter(o=>R[o]);
 return{t:'Download',h:`<section class="dl">${img('hero-gold','','fetchpriority="high"')}<div id="dl"><div class="cairn" aria-hidden="true">${[0,1,2,3].map(n=>`<img class="s" src="assets/brand/cairn-${n}.svg" alt="">`).join('')}</div><h1 class="big">Get Orvale</h1><p class="lede" style="margin-top:8px"><span class="num">${v.v}</span>${v.name?' '+v.name:''} for Windows${R.linux?', Mac and Linux':' and Mac'}. Free while it is being built.</p>${url?'':`<p class="lede"><b>There is no installer yet.</b> For now you build Orvale from its source, in three steps.</p>`}<button class="press"><span><i class="gi" aria-hidden="true">&#xE0B0;</i><em>${url?'Download':'Build it'} for ${/iPhone|iPad|Android/i.test(navigator.userAgent)?'desktop':name[url?OS:BUILD]}</em></span></button><p style="margin-top:16px"><a class="more" href="#versions">What is new</a></p></div></section>
<section class="wrap" id="get" style="padding-top:60px;padding-bottom:110px" hidden><div class="bv note"><h2>${url?'Your download is starting':'Build it in three steps'}</h2><p style="margin:10px 0 0">${url?'If nothing happens, use the link below. Orvale updates itself from then on, and updates never touch your worlds.':'You only do this the first time. After that the launcher updates the game by itself.'}</p></div>${url?`<div class="chips" id="osc" style="margin-bottom:26px">${have.map(o=>`<button class="bv chip${o==OS?' on':''}" data-o="${o}">${name[o]}</button>`).join('')}</div><div id="stp">${how(OS)}</div>`:`<div class="chips" id="osc" style="margin-bottom:26px">${['win','mac'].map(o=>`<button class="bv chip${o==BUILD?' on':''}" data-o="${o}">${name[o]}</button>`).join('')}</div><div id="stp">${steps(BUILD)}</div>`}</section>`,
 go(){const dl=$('#dl'),b=$('.press',dl),g=$('#get');b.onclick=()=>{if(dl.classList.contains('go')){g.scrollIntoView({behavior:calm?'auto':'smooth'});return}dl.classList.add('go');$('em',b).textContent='Stacking stones';g.hidden=false;setTimeout(()=>{$('em',b).textContent=url?'On its way':'Show me the steps';if(url)location.href=url;g.scrollIntoView({behavior:calm?'auto':'smooth'})},calm?0:1700)};
  const o=$('#osc');if(o)o.onclick=e=>{const c=e.target.closest('[data-o]');if(!c)return;$$('.chip',o).forEach(x=>x.classList.toggle('on',x==c));$('#stp').innerHTML=(url?how:steps)(c.dataset.o)}}}};

const missing=id=>({t:'Wanted page',h:`<div class="wrap ctr" style="padding-top:190px;padding-bottom:160px"><h1 class="big">Nobody has written this yet</h1><p class="lede">There is no page called “${esc(id.replace(/^item-/,'').replace(/[-_]/g,' '))}”. It may be planned, renamed or still unexplored.</p><div class="acts" style="margin-top:28px"><button class="bv btn pri" data-search>Search the wiki</button><a class="bv btn" href="#wiki">Wiki home</a></div></div>`});

/* ---------- 5. router ---------- */
const main=$('#main'),NAV=[['world','World'],['ondras-garden','Holds','cat-folds'],['wiki','Wiki'],['index','Mechanics'],['codex','Codex'],['versions','Versions']].map(x=>[x[2]||x[0],x[1]]);
$('.nav').innerHTML=NAV.map(n=>`<a href="#${n[0]}" data-n="${n[0]}">${n[1]}</a>`).join('');
$('.foot').innerHTML=`<div class="wrap"><div><a class="brand" href="#home">${$('.brand img').outerHTML}</a><p style="margin-top:12px">Runs on Terrane, a voxel engine written from scratch in Rust. Every screenshot here was taken in the game.</p></div>${[['Play',[['download','Download'],['versions','Versions'],['first-hour','Your first hour'],['controls','Controls']]],['Wiki',[['wiki','Wiki home'],['index','Mechanics A to Z'],['items','Items'],['attributes','Attributes']]],['World',[['world','Biomes and seasons'],['cat-folds','Holds and Thinways'],['bestiary','Bestiary'],['codex','The Codex']]]].map(([t,l])=>`<div><h4>${t}</h4>${l.map(x=>`<a href="#${x[0]}">${x[1]}</a>`).join('')}</div>`).join('')}</div>`;
const HOME_TITLE=document.title;let onscroll2=null,cleanup=[];const memo={};let here=null;
const MOVED={'farm-animals':'pig'};
function find(id){
 id=MOVED[id]||id;
 if(P[id])return P[id]();if(/^v\d/.test(id))return P.versions(id);
 if(id.startsWith('item-')){const i=item(id.slice(5));return i?itemPage(i):missing(id)}
 if(id.startsWith('stat-')&&ST[id.slice(5)])return statPage(id.slice(5));
 if(id.startsWith('cat-')&&CATS[id.slice(4)])return catPage(id.slice(4));
 if(ART[id])return article(ART[id]);if(BIO[id])return biomePage(BIO[id]);if(SK[id])return skillPage(SK[id]);if(COD[id])return tome(COD[id]);return missing(id)}
function route(){const id=decodeURIComponent(location.hash.slice(1))||'home';if(id=='main')return;
 if(here)memo[here]=scrollY;cleanup.forEach(f=>f());cleanup=[];onscroll2=null;hideTip();closeScrim();$('.top').classList.remove('open');$('.burger').setAttribute('aria-expanded','false');
 const p=find(id);here=id;const pi=id.startsWith('item-')&&item(id.slice(5)),pp=page(id);main.style.setProperty('--pc',pi?tx(rc(pi.r)):pp?pp.c:'#D9A94F');main.innerHTML=`<div class="pg">${p.h}</div>`;document.title=id=='home'?HOME_TITLE:p.t+' · Orvale';
 const p2=page(id),sec=/^v\d/.test(id)?'versions':COD[id]?'codex':P[id]?id:BIO[id]?'world':p2&&p2.cat=='folds'||id=='cat-folds'?'cat-folds':'wiki';$$('.nav a').forEach(a=>a.classList.toggle('on',a.dataset.n==sec&&id!='home'&&id!='download'));
 scrollTo({top:back?memo[id]||0:0,behavior:'instant'});back=false;frame();if(p.go)p.go();watch();tick()}
/* tables scroll inside a frame, and gallery shots get a stroke, without the content having to ask for it */
function frame(){const wrap=(el,c)=>{const w=document.createElement('div');w.className=c;el.replaceWith(w);w.append(el)};$$('table',main).forEach(t=>{const s=t.closest('.scroll');s?wrap(s,'tbl'):(wrap(t,'scroll'),wrap(t.parentNode,'tbl'))});$$('.shots img',main).forEach(i=>wrap(i,'shot'))}
let back=false;addEventListener('popstate',()=>back=true);document.addEventListener('click',()=>back=false,true);
addEventListener('hashchange',route);

/* reveals and bars */
const io=new IntersectionObserver(es=>es.forEach(e=>{if(!e.isIntersecting)return;e.target.classList.add('in');if(e.target.dataset.w)e.target.style.width=e.target.dataset.w+'%';io.unobserve(e.target)}),{rootMargin:'0px 0px -6% 0px'});
const watch=()=>$$('.rv,.fl',main).forEach(x=>io.observe(x));
let q=false;const tick=()=>{q=false;$('.top').classList.toggle('solid',scrollY>30);if(onscroll2)onscroll2()};
addEventListener('scroll',()=>{if(!q){q=true;requestAnimationFrame(tick)}},{passive:true});addEventListener('resize',tick);

/* ---------- 6. tooltips ---------- */
const tip=$('#ftip');let tipFor=null,tapped=null;
const wcard=(c,t,body,im,foot)=>`<div class="wt" style="--c:${c}"><div>${im?`<img src="img/${im}.webp" alt="">`:''}<div class="p"><h4>${t}</h4>${body}${foot?`<span class="f">${foot}</span>`:''}</div></div></div>`;
function tipFrom(el){const d=el.dataset;
 if(d.it)return tipHTML(IT[d.it]);
 if(d.st){const s=ST[d.st],top=D.items.filter(i=>i.tip&&i.tip.stats).map(i=>[i,(i.tip.stats.find(x=>x[0]==d.st)||[0,0])[1]]).filter(x=>x[1]>0).sort((a,b)=>b[1]-a[1]).slice(0,3);return wcard(tx(s.hex),gi(s.icon,s.hex)+esc(s.name),`<p>${esc(s.text)}</p>${top.length?dv('Best sources')+top.map(([i,v])=>`<div class="sr"><span class="k" style="color:${tx(rc(i.r))}">${esc(i.n)}</span><span class="d"></span><span class="v" style="color:${tx(s.hex)}">${sign(v)}</span></div>`).join(''):''}`)}
 if(d.term){const t=window.TERMS[d.term];return t?wcard(t[2],t[0],`<p>${t[1]}</p>`):''}
 if(d.wk){const p=page(d.wk);return p?wcard(p.c,gi(p.g,p.c)+esc(p.t),`<p>${esc(p.s)}</p>`,p.img,`${p.k}${p.st&&p.st!='live'?', '+STAT[p.st][0].toLowerCase():''}`):''}
 if(d.tt){const[t,b,c,x]=d.tt.split('|');return wcard(c,esc(t),`<p>${esc(b)}</p>${x?`<p>${chat(x)}</p>`:''}`)}return''}
const SEL='[data-it],[data-st],[data-term],[data-wk],[data-tt]';
function hideTip(){tip.classList.remove('on','tap');tipFor=tapped=null}
let tw=0,th=0;function place(x,y){const w=tw,h=th;let l=x+18,t=y+16;if(l+w>innerWidth-8)l=x-w-18;if(l<8)l=Math.max(8,innerWidth-w-8);if(t+h>innerHeight-8)t=Math.max(8,innerHeight-h-8);tip.style.transform=`translate(${l}px,${t}px)`}
function show(el,x,y){if(tipFor!==el){const h=tipFrom(el);if(!h)return hideTip();tip.innerHTML=h;tipFor=el;tw=tip.offsetWidth;th=tip.offsetHeight}tip.classList.add('on');place(x,y)}
document.addEventListener('pointerover',e=>{if(e.pointerType!='mouse')return;const el=e.target.closest(SEL);if(el)show(el,e.clientX,e.clientY);else if(tipFor)hideTip()});
document.addEventListener('pointermove',e=>{if(e.pointerType=='mouse'&&tip.classList.contains('on')&&!tip.classList.contains('tap'))place(e.clientX,e.clientY)},{passive:true});
document.documentElement.addEventListener('pointerleave',e=>{if(e.pointerType=='mouse')hideTip()});
document.addEventListener('focusin',e=>{const el=e.target.closest&&e.target.closest(SEL);if(el&&el.matches(':focus-visible')){const r=el.getBoundingClientRect();show(el,r.right-10,r.bottom-10)}});
document.addEventListener('focusout',()=>{if(!tip.classList.contains('tap'))hideTip()});
/* on touch the first tap shows the tooltip, and a button in it opens the page */
document.addEventListener('click',e=>{if(e.target.closest('#ftip'))return e.target.closest('a')?hideTip():0;const el=e.target.closest('[data-it],[data-st],[data-term],[data-tt]');
 if(lastType!='touch')return;if(!el){hideTip();return}
 e.preventDefault();const h=tipFrom(el),href=el.getAttribute('href');tip.innerHTML=h+`<div class="tapbar">${href?`<a class="bv btn pri" href="${href}">Open page</a>`:''}<button class="bv btn" data-x>Close</button></div>`;tipFor=el;tip.style.transform='';tip.classList.add('on','tap')});
tip.addEventListener('click',e=>{if(e.target.closest('[data-x]'))hideTip()});
let lastType='mouse';document.addEventListener('pointerdown',e=>lastType=e.pointerType,true);

/* ---------- 7. search, lightbox, toast ---------- */
const scrim=$('#scrim');let backTo=null;
function closeScrim(){if(!scrim.classList.contains('on'))return;scrim.classList.remove('on');scrim.innerHTML='';document.body.style.overflow='';if(backTo&&backTo.isConnected)backTo.focus()}
function openScrim(h){backTo=document.activeElement;scrim.innerHTML=h;scrim.classList.add('on');document.body.style.overflow='hidden';hideTip()}
scrim.onclick=e=>{if(e.target==scrim||e.target.closest('.res a')||e.target.closest('.lightbox'))closeScrim()};
/* one line about an item, written from its own data */
const plain=s=>s.replace(/&[0-9a-fl-or]/gi,'');
let MADE=null;function about(i){if(!MADE){MADE=new Map;D.recipes.forEach(r=>{const m=item(r[0]);if(m&&!MADE.has(m))MADE.set(m,'Made from '+list([...new Set(r[2].map(k=>((item(k[0])||{}).n||D.recipeNames[k[0]]||k[0]).toLowerCase()))]))});D.smelts.forEach(s=>{const m=item(s[1]);if(m&&!MADE.has(m))MADE.set(m,`Smelted from ${(item(s[0])||{n:s[0]}).n.toLowerCase()}`)})}
 const t=i.tip||{},o=[];if(t.stats&&t.stats.length)o.push(t.stats.slice(0,3).map(([k,v])=>`${sign(v)} ${(ST[k]||{name:k}).name}`).join(', '));if(t.ab)o.push('Ability: '+t.ab.name);
 if(MADE.has(i))o.push(MADE.get(i));const u=USED[i.id];if(o.length<2&&FOUND[i.id])o.push(cap(foundLine(i)));if(o.length<2&&u)o.push(`Used in ${u.size} recipe${u.size>1?'s':''}`);if(!o.length&&t.lines&&t.lines[0])o.push(plain(t.lines[0]).replace(/\.$/,''));
 return(o.length?o.slice(0,2).join('. '):'Found, traded for or dropped, with no recipe')+'.'}
const list=l=>l.length<2?l.join(''):l.slice(0,-1).join(', ')+' and '+l[l.length-1];
/* groups in the order they show when scores tie: key, name, colour */
const GR=[['p','Pages','#FFAA00'],['g','Guides','#55FF55'],['w','World','#55FFFF'],['i','Items','#FF55FF'],['c','Codex','#AAAAFF'],['v','Versions','#FFFF55']],GRN=Object.fromEntries(GR.map(x=>[x[0],x]));
const PAGES=[['world','The world','E05D','Biomes, seasons and weather on one page.'],['wiki','Wiki home','E05C','Every category, the item of the day and what changed.'],['index','Mechanics A to Z','E03A','Every system in the game in one list.'],['items','All items','E05E','Every item with its real tooltip, by rarity and kind.'],['codex','The Codex','E05C','What the world remembers about itself.'],['versions','Versions','E03F','Every release and what it changed.'],['download','Download','E0B1','Get the game for Windows or Mac.']];
let IX=null;const index=()=>{if(IX)return IX;const seen=new Set;IX=[...PAGES.map(x=>({t:x[1],h:x[0],k:'Page',c:'#FFAA00',i:gi(x[2],'#FFAA00'),x:x[3],w:3,g:'p'})),
 ...[...A.map(a=>a.id),...S.map(s=>s.id).filter(i=>!ART[i]),...B.map(b=>b.id),...window.CODEX.filter(c=>c.open).map(c=>c.id),...D.stats.map(s=>'stat-'+s.key)].map(i=>{const p=page(i);return{t:p.t,h:i,k:p.k,c:p.c,i:gi(p.g,p.c),x:p.s,w:2,g:COD[i]?'c':p.cat=='world'?'w':'g'}}),
 ...D.items.filter(i=>{const k=i.n+i.r+kind(i);return!seen.has(k)&&seen.add(k)}).map(i=>({t:i.n,h:'item-'+slug(i),k:i.r+' '+kind(i).toLowerCase(),c:tx(rc(i.r)),i:ico(i),it:i,w:1,g:'i'})),
 ...D.enchants.map(e=>({t:e.name,h:'enchanting',k:'Enchant',c:tx(e.c),i:gi('E055',tx(e.c)),x:e.blurb,w:1,g:'g'})),...V.map(v=>({t:v.v+(v.name?' '+v.name:''),h:v.v,k:date(v.d),c:vc(v),i:gi('E03F',vc(v)),x:v.ch.length?v.ch[0][0]:'',w:0,g:'v'}))];
 IX.forEach(e=>{e.l=e.t.toLowerCase();e.m=((e.x||'')+' '+e.k).toLowerCase()});return IX};
/* letters apart, counting two swapped letters as one slip */
function apart(a,b){let p2,p=[...Array(b.length+1).keys()];for(let i=1;i<=a.length;i++){const c=[i];for(let j=1;j<=b.length;j++){c[j]=Math.min(p[j]+1,c[j-1]+1,p[j-1]+(a[i-1]!=b[j-1]));if(i>1&&j>1&&a[i-1]==b[j-2]&&a[i-2]==b[j-1])c[j]=Math.min(c[j],p2[j-2]+1)}p2=p;p=c}return p[b.length]}
function find2(s){const w=s.split(/\s+/),hit=[];for(const e of index()){let k=e.l==s?100:e.l.startsWith(s)?60:e.l.includes(' '+s)?40:0;if(!k){for(const x of w){const n=e.l.startsWith(x)||e.l.includes(' '+x)?18:e.l.includes(x)?10:e.m.includes(x)?3:0;if(!n){k=0;break}k+=n/w.length}}if(k)hit.push([k+e.w*4-e.t.length*.05,e])}
 if(hit.length||s.length<3)return{hit:hit.sort((a,b)=>b[0]-a[0]).map(x=>x[1])};
 const slip=s.length>6?2:1;return{near:true,hit:index().map(e=>[Math.min(apart(s,e.l),...e.l.split(' ').flatMap(x=>[x,x.slice(0,s.length),x.slice(0,s.length+1)].map(y=>apart(s,y)))),e]).filter(x=>x[0]<=slip).sort((a,b)=>a[0]-b[0]||b[1].w-a[1].w).slice(0,12).map(x=>x[1])}}
const recent={get(){try{return JSON.parse(localStorage.getItem('orvale.recent'))||[]}catch(e){return[]}},add(h){try{localStorage.setItem('orvale.recent',JSON.stringify([h,...recent.get().filter(x=>x!=h)].slice(0,5)))}catch(e){}}};
function search(){openScrim(`<div class="bv sheet find" role="dialog" aria-label="Search"><div class="ftop">${field('sq',`Search ${num(D.items.length)} items and every page`)}<button class="bv fx" data-shut aria-label="Close search">${gi('2716')}</button></div><div class="ftabs" role="group" aria-label="Show"></div><div class="fbody"><div class="res" id="sres" role="listbox" aria-label="Results"></div><aside class="prev" aria-hidden="true"></aside></div><div class="fkeys" aria-hidden="true"><span><kbd>Enter</kbd> open</span><span><kbd>Tab</kbd> filter</span><span><kbd>Esc</kbd> close</span><span class="n"></span></div></div>`);
 const f=$('input',scrim),r=$('.res',scrim),tabs=$('.ftabs',scrim),pv=$('.prev',scrim),cnt=$('.fkeys .n',scrim);let sel=0,tab='',l=[],shown=[];Object.entries({role:'combobox','aria-expanded':'true','aria-controls':'sres','aria-autocomplete':'list'}).forEach(x=>f.setAttribute(...x));
 const mark=(t,s)=>{if(!s)return esc(t);const w=s.split(/\s+/).filter(Boolean).map(x=>x.replace(/[^\w]/g,'\\$&'));return t.split(new RegExp(`(${w.join('|')})`,'gi')).map((x,i)=>i%2?`<mark>${esc(x)}</mark>`:esc(x)).join('')};
 const pick=(i,scroll)=>{const a=$$('a',r);a.forEach((x,n)=>{x.classList.toggle('on',n==i);x.setAttribute('aria-selected',n==i)});sel=i;const e=shown[i];if(!e){pv.innerHTML='';f.removeAttribute('aria-activedescendant');return}f.setAttribute('aria-activedescendant','sr'+i);if(scroll)a[i].scrollIntoView({block:'nearest'});
  if(pv.offsetParent){const p=e.it?null:page(e.h);pv.innerHTML=e.it?tipHTML(e.it):wcard(e.c,e.i+esc(e.t),`<p>${esc(e.x||e.k)}</p>`,p&&p.img,'')}};
 const line=(e,s)=>`<a role="option" id="sr${shown.push(e)-1}" href="#${e.h}" tabindex="-1" style="--c:${e.c}"><i class="pl">${e.i}</i><span><b>${mark(e.t,s)}</b><em>${mark(e.it?e.x||(e.x=about(e.it)):e.x||'',s)}</em></span><small>${esc(e.k)}</small></a>`;
 const group=(n,c,x)=>`<h3 class="px" style="--c:${c}">${n}</h3>${x}`;
 const draw=()=>{const s=f.value.trim().toLowerCase().replace(/\s+/g,' '),q=s?find2(s):null;shown=[];r.scrollTop=0;l=q?q.hit:[];let h='';
  if(!s){const g=x=>index().find(e=>e.h==x),rec=recent.get().map(g).filter(Boolean);h=(rec.length?group('Recent','#AAAAFF',rec.map(e=>line(e)).join('')):'')+group('Good places to start','#FFAA00',['first-hour','items','biomes','fishing','enchanting','ondras-garden'].map(g).filter(Boolean).map(e=>line(e)).join(''))}
  else if(!l.length)h=`<div class="none">${MAG}<h3 class="px" style="--c:#FF7A6B">Nothing called that</h3><p>Try fewer letters, or the name of a thing: sword, wheat, cherry.</p></div>`;
  else{const n={};l.forEach(e=>(n[e.g]??=[]).push(e));if(tab&&!n[tab])tab='';
   if(tab)h=group(GRN[tab][1],GRN[tab][2],n[tab].slice(0,60).map(e=>line(e,s)).join(''));
   else h=(q.near?`<p class="near">Nothing is spelled “${esc(s)}”. These are close.</p>`:'')+Object.keys(n).map(k=>group(GRN[k][1],GRN[k][2],n[k].slice(0,q.near?12:k==l[0].g?6:4).map(e=>line(e,s)).join('')+(n[k].length>(k==l[0].g?6:4)&&!q.near?`<button class="all" data-t="${k}">All ${n[k].length} ${GRN[k][1].toLowerCase()}</button>`:''))).join('');
   tabs.innerHTML=[['','All','#F1F3FD',l.length],...GR.filter(x=>n[x[0]]).map(x=>[...x,n[x[0]].length])].map(x=>`<button class="bv chip${x[0]==tab?' on':''}" data-t="${x[0]}" aria-pressed="${x[0]==tab}" style="--c:${x[2]}">${x[0]?'<i class="dot"></i>':''}${x[1]}<span class="num">${x[3]}</span></button>`).join('')}
  tabs.hidden=!l.length;r.innerHTML=h;cnt.textContent=l.length?`${num(l.length)} result${l.length>1?'s':''}`:'';pick(0)};
 $('.find',scrim).addEventListener('click',e=>{const t=e.target.closest('[data-t]');if(t){tab=t.dataset.t;draw();f.focus()}if(e.target.closest('[data-shut]'))closeScrim();const a=e.target.closest('.res a');if(a)recent.add(a.getAttribute('href').slice(1))});
 r.addEventListener('pointermove',e=>{const a=e.target.closest('a');if(a&&e.pointerType=='mouse'){const i=+a.id.slice(2);if(i!=sel)pick(i)}});
 f.oninput=draw;f.onkeydown=e=>{const n=shown.length;if((e.key=='ArrowDown'||e.key=='ArrowUp')&&n){e.preventDefault();pick((sel+(e.key=='ArrowDown'?1:-1)+n)%n,true)}if(e.key=='Enter'&&shown[sel]){e.preventDefault();$$('a',r)[sel].click()}};draw();f.focus()}
addEventListener('keydown',e=>{const typing=/INPUT|TEXTAREA/.test(document.activeElement.tagName);if((e.key=='/'&&!typing)||((e.ctrlKey||e.metaKey)&&e.key.toLowerCase()=='k')){e.preventDefault();search()}if(e.key=='Escape'){closeScrim();hideTip()}});
let tt;const toast=t=>{const el=$('#toast');el.textContent=t;el.classList.add('on');clearTimeout(tt);tt=setTimeout(()=>el.classList.remove('on'),1800)};
document.addEventListener('click',e=>{const t=e.target;
 if(t.closest('[data-search]'))return search();
 if(t.closest('.burger')){const o=$('.top').classList.toggle('open');$('.burger').setAttribute('aria-expanded',o);return}
 if(t.closest('.sidebtn')){t.closest('.side').classList.toggle('open');return}
 const g=t.closest('[data-go]');if(g){location.hash=g.dataset.go;return}
 if(t.closest('[data-random]')){const l=[...A.map(a=>a.id),...B.map(b=>b.id),...S.map(s=>s.id)];location.hash=l[Math.random()*l.length|0];return}
 const c=t.closest('[data-copy]');if(c){const s=c.dataset.copy,sel=()=>{const r=document.createRange();r.selectNodeContents(c.previousElementSibling);getSelection().removeAllRanges();getSelection().addRange(r);toast('Selected. Press Ctrl or Cmd and C.')};navigator.clipboard?navigator.clipboard.writeText(s).then(()=>toast('Copied'),sel):sel();return}
 const im=t.closest('.shots img,.inf .im');if(im)openScrim(`<div class="lightbox" role="dialog" aria-label="${esc(im.alt)}"><button class="bv x" aria-label="Close">${gi('2716')}</button><div class="shot"><img src="${im.getAttribute('src')}" alt="${esc(im.alt)}"></div><p>${esc(im.alt)}</p></div>`)});

/* ---------- 8. page behaviour ---------- */
function home(){const rest=()=>$$('.sky [data-src]').forEach(m=>{m.src=m.dataset.src;m.removeAttribute('data-src')});document.readyState=='complete'?rest():addEventListener('load',rest,{once:true});
 /* hero: drag the sun and the same view changes hour. It drifts by itself until touched. */
 const im=$$('.sky img'),orb=$('.orb'),r=$('.sun input'),lb=$$('.sun .lb button'),sky=$('.sky');let v=200,want=200,held=false,dir=1,raf,vis=true,last=0;
 const paint=()=>{const f=v/100,i=Math.min(3,Math.floor(f)),k=f-i;im.forEach((m,j)=>m.style.opacity=j==i?1:j==i+1?k:0);const t=v/400,u=1-t,x=u*u*20+2*u*t*310+t*t*600,y=u*u*84+2*u*t*-48+t*t*84,n=t>.82;orb.setAttribute('transform',`translate(${x} ${y})`);orb.children[0].setAttribute('fill',n?'#7D82A8':t>.62?'#E07A5F':'#F7B45A');orb.children[1].setAttribute('fill',n?'#F4EBD0':'#FFF1C2');lb.forEach((b,j)=>b.classList.toggle('on',j==Math.round(f)))};
 const loop=t=>{raf=requestAnimationFrame(loop);if(!vis)return;const dt=Math.min(50,t-last);last=t;if(!held&&!calm){want+=dir*dt*.0085;if(want>=400||want<=0){dir*=-1;want=Math.max(0,Math.min(400,want))}}if(Math.abs(want-v)>.05){v+=(want-v)*(held?.14:1);if(!held)r.value=v;paint()}};
 r.oninput=()=>{held=true;want=+r.value;if(calm){v=want;paint()}};lb.forEach((b,i)=>b.onclick=()=>{held=true;want=i*100;r.value=want;if(calm){v=want;paint()}});paint();raf=requestAnimationFrame(loop);cleanup.push(()=>cancelAnimationFrame(raf));
 const hero=$('.hero');if(!calm)hero.addEventListener('pointermove',e=>{if(e.pointerType=='mouse')sky.style.transform=`translate(${(e.clientX/innerWidth-.5)*-1.4}%,${(e.clientY/innerHeight-.5)*-1.2+0}%)`});
 /* biome strip */
 const sp=$('.strip'),bs=$$('.bio'),ds=$$('.dots button');let cur=-1;const mid=()=>{const c=sp.scrollLeft+sp.clientWidth/2;let b=0,m=1e9;bs.forEach((x,i)=>{const d=Math.abs(x.offsetLeft+x.offsetWidth/2-c);if(d<m){m=d;b=i}});if(b!=cur){cur=b;bs.forEach((x,i)=>x.classList.toggle('on',i==b));ds.forEach((x,i)=>x.classList.toggle('on',i==b))}};
 const to=i=>{i=Math.max(0,Math.min(bs.length-1,i));sp.scrollTo({left:bs[i].offsetLeft+bs[i].offsetWidth/2-sp.clientWidth/2,behavior:calm?'auto':'smooth'})};sp.addEventListener('scroll',mid,{passive:true});$$('.arr').forEach(b=>b.onclick=()=>to(cur+ +b.dataset.s));ds.forEach((d,i)=>d.onclick=()=>to(i));bs.forEach((b,i)=>b.addEventListener('click',e=>{if(i!=cur){e.preventDefault();to(i)}}));{const b=bs[2];sp.scrollLeft=b.offsetLeft+b.offsetWidth/2-sp.clientWidth/2}mid();
 /* hemwheel */
 const core=$('.wheel .core'),hs=$$('.wheel a'),pick=i=>{const h=window.HOLDS[i];core.style.setProperty('--c',tx(h.c));core.style.setProperty('--h',h.h);core.innerHTML=`<b>${esc(h.n)}</b><span>${h.s}</span><span style="color:${h.st=='Open'||i==0?'#55FF55':'var(--faint)'}">${h.st}</span>`;hs.forEach((x,j)=>x.classList.toggle('on',i==j))};hs.forEach((x,i)=>{x.addEventListener('pointerenter',()=>pick(i));x.addEventListener('focus',()=>pick(i));x.addEventListener('click',e=>{if(lastType=='touch'&&!x.dataset.ok){e.preventDefault();hs.forEach(y=>delete y.dataset.ok);x.dataset.ok=1;pick(i)}})});pick(3);
 /* reading line and the pinned story */
 const ws=$$('.say span'),st=$('.story'),pi=$$('.pin img'),bt=$$('.beat');
 onscroll2=()=>{vis=scrollY<innerHeight;const a=$('.say').getBoundingClientRect(),k=(innerHeight*.86-a.top)/(innerHeight*.42+a.height*.4)*ws.length;ws.forEach((w,i)=>w.classList.toggle('lit',i<k||calm));const y=innerHeight/2-st.getBoundingClientRect().top;let n=0;bt.forEach((b,i)=>{if(b.offsetTop<y)n=i});pi.forEach((p,i)=>p.classList.toggle('on',i==n))}}

/* the item turning on its page: the game's own voxel model, loaded only when it is needed */
const models={},getModel=i=>(models[i.ic%40]??=new Promise((ok,no)=>{const s=document.createElement('script');s.src=`js/models/${i.ic%40}.js`;s.onload=ok;s.onerror=no;document.head.append(s)})).then(()=>window.MODELS[i.id]);
const VS=`attribute vec3 p;attribute vec3 n;attribute vec4 c;uniform mat4 m;uniform mat3 r;varying vec3 v;void main(){gl_Position=m*vec4(p,1.);vec3 q=normalize(r*n);float l=.5+.5*max(dot(q,normalize(vec3(-.35,.8,.55))),0.)+.12*max(q.z,0.);vec3 sh=vec3(.227,.247,.42);v=c.a>.5?c.rgb:mix(sh*c.rgb*1.6,c.rgb,clamp(l,0.,1.15));}`,FS=`precision mediump float;varying vec3 v;void main(){gl_FragColor=vec4(v,1.);}`;
function mesh(pc){const dec=t=>Uint8Array.from(atob(t),c=>c.charCodeAt(0)),R=new Int8Array(dec(pc.b).buffer),Q=dec(pc.k),K=pc.c.map(h=>[1,3,5].map(i=>parseInt(h.substr(i,2),16)/255)),vox=new Map,key=(x,y,z)=>x+','+y+','+z;
 let g=0;const gcd=(a,b)=>b?gcd(b,a%b):Math.abs(a);for(const n of R)g=gcd(g,n);g=g||1;const mn=[1e9,1e9,1e9],mx=[-1e9,-1e9,-1e9];
 for(let j=0;j<Q.length;j++){const o=[0,1,2,3,4,5].map(k=>R[j*6+k]/g);for(let k=0;k<3;k++){mn[k]=Math.min(mn[k],o[k]);mx[k]=Math.max(mx[k],o[k+3])}for(let x=o[0];x<o[3];x++)for(let y=o[1];y<o[4];y++)for(let z=o[2];z<o[5];z++)vox.set(key(x,y,z),Q[j])}
 const ct=mn.map((v,i)=>(v+mx[i])/2),s=2/Math.max(...mx.map((v,i)=>v-mn[i])),P=[],N=[],C=[];
 for(const[k,b]of vox){const o=k.split(',').map(Number);for(let ax=0;ax<3;ax++)for(const d of[1,-1]){const nb=o.slice();nb[ax]+=d;if(vox.has(key(...nb)))continue;const u=(ax+1)%3,w=(ax+2)%3,q=(a,c)=>{const v=o.slice();if(d>0)v[ax]++;v[u]+=a;v[w]+=c;return v.map((t,i)=>(t-ct[i])*s)},f=[0,0,0];f[ax]=d;for(const v of d>0?[q(0,0),q(1,0),q(1,1),q(0,0),q(1,1),q(0,1)]:[q(0,0),q(1,1),q(1,0),q(0,0),q(0,1),q(1,1)]){P.push(...v);N.push(...f);C.push(...K[b&127],b>>7)}}}
 return{P,N,C,n:P.length/3}}
async function stage(i){const box=$('.stage'),note=$('.stage small');let M;try{M=await getModel(i)}catch(e){}if(!M||!box.isConnected)return;
 const cv=document.createElement('canvas'),gl=cv.getContext('webgl',{antialias:true,alpha:true,premultipliedAlpha:false});if(!gl)return;$('.ico',box).replaceWith(cv);note.textContent=touch()?'Drag to turn':'Drag to turn, scroll to zoom';cv.setAttribute('aria-label','3D model of '+i.n);cv.setAttribute('role','img');
 const sh=(t,s)=>{const o=gl.createShader(t);gl.shaderSource(o,s);gl.compileShader(o);return o},pr=gl.createProgram();gl.attachShader(pr,sh(gl.VERTEX_SHADER,VS));gl.attachShader(pr,sh(gl.FRAGMENT_SHADER,FS));gl.linkProgram(pr);gl.useProgram(pr);const m=mesh(M);
 for(const[n,a,z]of[['p',m.P,3],['n',m.N,3],['c',m.C,4]]){gl.bindBuffer(gl.ARRAY_BUFFER,gl.createBuffer());gl.bufferData(gl.ARRAY_BUFFER,new Float32Array(a),gl.STATIC_DRAW);const l=gl.getAttribLocation(pr,n);gl.enableVertexAttribArray(l);gl.vertexAttribPointer(l,z,gl.FLOAT,false,0,0)}
 const um=gl.getUniformLocation(pr,'m'),ur=gl.getUniformLocation(pr,'r');gl.enable(gl.DEPTH_TEST);gl.enable(gl.CULL_FACE);let yaw=.6,pit=.3,zoom=1,auto=!calm,raf,last=0,pv=null;
 const mul=(a,b)=>{const o=Array(16).fill(0);for(let i=0;i<4;i++)for(let j=0;j<4;j++)for(let k=0;k<4;k++)o[j*4+i]+=a[k*4+i]*b[j*4+k];return o};
 const draw=t=>{raf=requestAnimationFrame(draw);const dt=Math.min(50,t-(last||t));last=t;if(auto)yaw+=dt*.0007;const dpr=Math.min(2,devicePixelRatio),W=cv.clientWidth*dpr|0,H=cv.clientHeight*dpr|0;if(cv.width!=W||cv.height!=H){cv.width=W;cv.height=H}gl.viewport(0,0,W,H);gl.clear(gl.COLOR_BUFFER_BIT|gl.DEPTH_BUFFER_BIT);
  const cy=Math.cos(yaw),sy=Math.sin(yaw),cp=Math.cos(pit),sp=Math.sin(pit),R=[cy,sp*sy,-cp*sy,0,0,cp,sp,0,sy,-sp*cy,cp*cy,0,0,0,0,1],d=3.9/zoom,f=1/Math.tan(.35);
  gl.uniformMatrix4fv(um,false,new Float32Array(mul([f*H/W,0,0,0,0,f,0,0,0,0,-20.1/19.9,-1,0,0,-4/19.9,0],mul([1,0,0,0,0,1,0,0,0,0,1,0,0,0,-d,1],R))));gl.uniformMatrix3fv(ur,false,new Float32Array([R[0],R[1],R[2],R[4],R[5],R[6],R[8],R[9],R[10]]));gl.drawArrays(gl.TRIANGLES,0,m.n)};
 cv.onpointerdown=e=>{cv.setPointerCapture(e.pointerId);pv=[e.clientX,e.clientY];auto=false};cv.onpointermove=e=>{if(!pv)return;yaw+=(e.clientX-pv[0])*.01;pit=Math.max(-1.4,Math.min(1.4,pit+(e.clientY-pv[1])*.01));pv=[e.clientX,e.clientY]};cv.onpointerup=cv.onpointercancel=()=>pv=null;
 cv.addEventListener('wheel',e=>{e.preventDefault();zoom=Math.max(.6,Math.min(2.6,zoom*Math.exp(-e.deltaY*.0015)))},{passive:false});raf=requestAnimationFrame(draw);cleanup.push(()=>{cancelAnimationFrame(raf);const x=gl.getExtension('WEBGL_lose_context');if(x)x.loseContext()})}

/* embers drifting over every page */
if(!calm){const cv=$('#embers'),g=cv.getContext('2d');let W,H,ps=[];const size=()=>{W=cv.width=innerWidth;H=cv.height=innerHeight;ps=Array.from({length:W<700?12:26},()=>({x:Math.random()*W,y:Math.random()*H,s:Math.random()<.7?2:3,v:.12+Math.random()*.3,p:Math.random()*7,c:Math.random()<.75?'#D9A94F':'#FFE7A8'}))};size();addEventListener('resize',size);
 let l=0;const f=t=>{requestAnimationFrame(f);if(document.hidden||t-l<32)return;l=t;g.clearRect(0,0,W,H);for(const p of ps){p.y-=p.v*2;p.x+=Math.sin(t*.0006+p.p)*.5;if(p.y<-6){p.y=H+6;p.x=Math.random()*W}g.globalAlpha=.18+.4*Math.abs(Math.sin(t*.0011+p.p));g.fillStyle=p.c;g.fillRect(p.x|0,p.y|0,p.s,p.s)}};requestAnimationFrame(f)}

document.documentElement.classList.add('js');history2();function history2(){try{window.history.scrollRestoration='manual'}catch(e){}}
route();
}
