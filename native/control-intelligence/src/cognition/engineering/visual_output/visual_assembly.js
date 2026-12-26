// Construct a spatial scene from acquired contours and measured relationships.
const CVAssembly=(()=>{
 const {el,acquire}=CVVocabulary,cl=(x,a,b)=>Math.max(a,Math.min(b,x)),esc=s=>s.replace(/[.*+?^${}()|[\]\\]/g,'\\$&'),round=v=>+v.toFixed(5);
 const nested=/\b(?:inside|within|in|through|fitted\s+into)\s+(?:(?:the|an?|one)\s+)?(?:(?:enclosed|open|transparent|empty|central)\s+)?(?:aperture|opening|cutout|hole|window)(?:s)?\s+(?:of|in)\b|\b(?:inside|within|in|through)\s+(?:(?:the|an?)\s+)?$/;
 const vocab=[['inside-aperture',nested],['left',/\b(left|west)\s+(?:side\s+)?of\b/],['right',/\b(right|east)\s+(?:side\s+)?of\b/],['above',/\b(above|overhead|north of|higher than)\b/],['below',/\b(below|beneath|underneath|south of|lower than)\b/],['behind',/\b(behind|in back of|underlapping)\b/],['front',/\b(in front of|covering part of|on top of)\b/],['overlap',/\b(overlap(?:s|ping)?|intersect(?:s|ing)?|partly cover(?:s|ing)?)\b/],['larger',/\b(larger than|bigger than|larger scale than)\b/],['smaller',/\b(smaller than|smaller scale than)\b/],...CVConstraintGraph.patterns];
 function read(brief,items){const names=items.map(x=>x.name.trim().toLowerCase());if(new Set(names).size!==names.length)throw Error('Use distinct original subject names.');
 let matches=[...brief.toLowerCase().matchAll(new RegExp('(?<![\\p{L}\\p{N}_])('+names.slice().sort((a,b)=>b.length-a.length).map(esc).join('|')+')(?![\\p{L}\\p{N}_])','gu'))];let constraints=[];
 for(let i=1;i<matches.length;i++){const a=matches[i-1],b=matches[i];if(a[0]===b[0])continue;const gap=brief.slice(a.index+a[0].length,b.index).toLowerCase();if(gap.length>80||/[.;:!?]/.test(gap))continue;const tail=brief.slice(b.index+b[0].length,b.index+b[0].length+45).toLowerCase();
 let raw=vocab.filter(([op,rex])=>rex.test(gap)&&(op!=='inside-aperture'||/\b(?:aperture|opening|cutout|hole|window)s?\b/.test(gap)||/^["”]?['’]s\s+(?:(?:enclosed|open|transparent|empty|central)\s+)?(?:aperture|opening|cutout|hole|window)\b/.test(tail)));if(raw.some(([op])=>op==='centered-on'))raw=raw.filter(([op])=>op==='centered-on');if(!raw.length){if(/\b(inside|outside|rotated|facing|reflecting|between)\b/.test(gap))throw Error('That visual relationship is not implemented.');continue;}
 if(/\b(not|never|without|avoid|except)\b/.test(gap))throw Error('An excluded spatial relationship needs clarification.');for(let [op]of raw){let x=names.indexOf(a[0]),y=names.indexOf(b[0]);if(['right','below','front','smaller'].includes(op)){[x,y]=[y,x];op={right:'left',below:'above',front:'behind',smaller:'larger'}[op];}if(!constraints.some(c=>c.x===x&&c.y===y&&c.op===op))constraints.push({x,y,op,source:brief.slice(a.index,b.index+b[0].length)});}}
 for(const clause of brief.split(/[.;!?\n]/)){if(!/\b(?:evenly spaced|equally spaced|regular intervals)\b/i.test(clause)||/\b(?:not|never|avoid|without)\b/i.test(clause))continue;const members=names.map((name,i)=>new RegExp('(?<![\\p{L}\\p{N}_])'+esc(name)+'(?![\\p{L}\\p{N}_])','iu').test(clause)?i:-1).filter(i=>i>=0);if(members.length>=3)constraints.push({x:members[0],y:members[1],members,op:'repeated-interval',axis:/\b(?:vertical|column)\b/i.test(clause)?'y':'x',source:clause.trim()});}if(items.length>1&&!constraints.length)throw Error('Describe at least one relation between the named source subjects; their positions are not guessed.');return modelOf(constraints,names);}
 function modelOf(constraints,names){const ordered=key=>{let done=[],todo=names.map((_,i)=>i),edges=constraints.filter(r=>r.op===key);while(todo.length){let k=todo.findIndex(i=>edges.every(r=>r.y!==i||done.includes(r.x)));if(k<0)throw Error('The requested '+key+' constraints contradict each other.');done.push(todo.splice(k,1)[0]);}return done;};for(const op of ['above','left','larger','inside-aperture'])ordered(op);return {constraints,order:ordered('behind'),names};}
 const pair=(a,b)=>a<b?a+':'+b:b+':'+a;function overlaps(model){return new Set(model.constraints.filter(c=>c.op==='behind'||c.op==='overlap'||c.op==='centered-on').map(c=>pair(c.x,c.y)));}
 function matrix(o,s,w,h){const [x,y,a,b]=o.bounds,f=s.scale*Math.min(w,h)/Math.max(a,b);return {f,x:s.x*w-(x+a/2)*f,y:s.y*h-(y+b/2)*f};}

 // A hole is a connected complement component that cannot reach the frame.
 // The label map and solid core are derived from the transformed contour, not
 // from the subject's nominal rectangle or the description that named it.
 function apertures(mask,w,h){
  const marks=new Int16Array(mask.length),pending=new Int32Array(mask.length),rank=new Uint16Array(mask.length),regions=[];let id=0;
  for(let i=0;i<mask.length;i++)if(!mask[i]&&!marks[i]){
   id++;let lo=0,hi=1,x0=w,y0=h,x1=0,y1=0,sx=0,sy=0,border=false;marks[i]=id;pending[0]=i;
   while(lo<hi){const p=pending[lo++],x=p%w,y=(p-x)/w; sx+=x;sy+=y;x0=Math.min(x,x0);x1=Math.max(x,x1);y0=Math.min(y,y0);y1=Math.max(y,y1);border||=x===0||x===w-1||y===0||y===h-1;
    const add=q=>{if(!mask[q]&&!marks[q]){marks[q]=id;pending[hi++]=q;}};
    if(x>0)add(p-1);if(x+1<w)add(p+1);if(y>0)add(p-w);if(y+1<h)add(p+w);
   }
   if(!border&&hi>=10)regions.push({id,count:hi,left:x0,right:x1,top:y0,bottom:y1,cx:sx/hi,cy:sy/hi});
  }
  for(const a of regions)for(let y=a.top;y<=a.bottom;y++)for(let x=a.left;x<=a.right;x++){const i=y*w+x;if(marks[i]===a.id)rank[i]=1+Math.min(rank[i-1],rank[i-w]);}
  for(const a of regions){let score=-Infinity,coreX=a.cx,coreY=a.cy,clearance=0;
   for(let y=a.bottom;y>=a.top;y--)for(let x=a.right;x>=a.left;x--){const i=y*w+x;if(marks[i]!==a.id)continue;rank[i]=Math.min(rank[i],1+rank[i+1],1+rank[i+w]);const next=rank[i]-.16*Math.hypot(x-a.cx,y-a.cy);if(next>score){score=next;coreX=x;coreY=y;clearance=rank[i];}}
   Object.assign(a,{coreX,coreY,clearance});
  }
  return{marks,regions};
 }
 function findPlacements(items,model,w,h){
  const byOuter=new Map(),best=new Map();
  for(const r of model.constraints)if(r.op==='inside-aperture'){if(!byOuter.has(r.y))byOuter.set(r.y,[]);byOuter.get(r.y).push(r.x);}
  const id=(x,y)=>x+':'+y;
  for(const [outer,inner]of byOuter){
   const {marks,regions}=apertures(items[outer].mask,w,h);
   const options=inner.map(j=>{
    const a=items[j],areas=new Map();for(let i=0;i<a.mask.length;i++)if(a.mask[i])areas.set(marks[i],1+(areas.get(marks[i])||0));
    return regions.map(hole=>{const fraction=(areas.get(hole.id)||0)/a.count,dx=(hole.coreX+.5)/w-a.cx,dy=(hole.coreY+.5)/h-a.cy;
     const radius=Math.max(1,hole.clearance-1),diameter=radius*1.72,sx=(a.right-a.left)*w,sy=(a.bottom-a.top)*h;
     const shrink=Math.min(1,diameter/Math.max(sx,sy)),loss=5*(1-fraction)**2+.4*(dx*dx+dy*dy)+.3*(1-shrink)**2;
     return{fraction,dx,dy,shrink,hole,loss};}).sort((a,b)=>a.loss-b.loss).slice(0,8);
   });
   // Joint assignment prevents two unrelated objects taking the same pocket.
   // Preserve the best grounded partial assignment rather than hallucinating openings.
   let selected=null,cost=Infinity;const visit=(j,used,picks,loss)=>{
    if(loss>=cost)return;if(j===inner.length){cost=loss;selected=picks.slice();return;}
    for(const v of options[j])if(!used.has(v.hole.id)){used.add(v.hole.id);picks.push(v);visit(j+1,used,picks,loss+v.loss);picks.pop();used.delete(v.hole.id);}
    picks.push(null);visit(j+1,used,picks,loss+8);picks.pop();
   };visit(0,new Set(),[],0);
   inner.forEach((v,j)=>best.set(id(v,outer),selected?.[j]||null));
  }return best;
 }
 function assess(items,layout,model,w,h){const rw=148,rh=Math.round(148*h/w),n=rw*rh,canvas=document.createElement('canvas');canvas.width=rw;canvas.height=rh;const c=canvas.getContext('2d',{willReadFrequently:true});let list=[];
 for(let j=0;j<items.length;j++){let i=items[j],t=matrix(i,layout[j],rw,rh);c.resetTransform();c.clearRect(0,0,rw,rh);c.setTransform(t.f,0,0,t.f,t.x,t.y);c.fill(i.path,'evenodd');const img=c.getImageData(0,0,rw,rh).data,mask=new Uint8Array(n);let count=0,x0=rw,y0=rh,x1=0,y1=0,xx=0,yy=0;for(let p=0;p<n;p++)if(img[4*p+3]>100){mask[p]=1;const y=Math.floor(p/rw),x=p-y*rw;xx+=x;yy+=y;x0=Math.min(x0,x);x1=Math.max(x1,x);y0=Math.min(y0,y);y1=Math.max(y1,y);count++;}if(!count)throw Error('The composition lost the original subject.');list.push({mask,count,cx:xx/count/rw,cy:yy/count/rh,left:x0/rw,right:(x1+1)/rw,top:y0/rh,bottom:(y1+1)/rh,sourceAreaRatio:Math.min(1,count/Math.max(1,i.pixels*t.f*t.f))});}
 let visible=items.map(()=>0),pairs={},nPairs={};for(let k=0;k<n;k++){let last=-1;for(const j of model.order)if(list[j].mask[k]){for(const i of model.order){if(i===j)break;if(list[i].mask[k]){const k=pair(i,j);nPairs[k]=(nPairs[k]||0)+1;}}last=j;}if(last>=0)visible[last]++;}
 for(let i=0;i<items.length;i++)for(let j=i+1;j<items.length;j++)pairs[pair(i,j)]=(nPairs[pair(i,j)]||0)/Math.min(list[i].count,list[j].count);
 let loss=0;const receipts=[],required=overlaps(model),nesting=findPlacements(list,model,rw,rh);for(const r of model.constraints){const extended=CVConstraintGraph.measure(r,list);if(extended){loss+=extended.loss;receipts.push(extended);continue;}const a=list[r.x],b=list[r.y],pct=pairs[pair(r.x,r.y)],near=required.has(pair(r.x,r.y));let value,goal;if(r.op==='left'){value=near?b.cx-a.cx:b.left-a.right;goal=near?.052:.026;}if(r.op==='above'){value=near?b.cy-a.cy:b.top-a.bottom;goal=near?.052:.033;}if(r.op==='larger'){value=Math.sqrt(a.count/b.count);goal=1.16;}if(r.op==='overlap'||r.op==='behind'){value=pct;goal=.10;loss+=1.2*Math.max(0,pct-.48)**2;}const fit=r.op==='inside-aperture'?nesting.get(r.x+':'+r.y):null;if(r.op==='inside-aperture'){value=fit?.fraction||0;goal=.98;}
 const miss=Math.max(0,goal-value);loss+=r.op==='larger'?.6*miss**2:r.op==='inside-aperture'?5*miss**2:3*miss**2;
 receipts.push({...r,observed:round(value),minimum:goal,established:value>=goal-.008,...(r.op==='inside-aperture'?{measurement:'foreground pixels in an enclosed transparent component',aperture:fit?{id:fit.hole.id,pixels:fit.hole.count,clearance:fit.hole.clearance}:null}:null)});}
 for(let i=0;i<items.length;i++){const vis=visible[i]/list[i].count;list[i].visibility=vis;loss+=3*Math.max(0,.52-vis)**2+2*Math.max(0,.94-list[i].sourceAreaRatio)**2;for(let j=i+1;j<items.length;j++){const v=pairs[pair(i,j)];if(!required.has(pair(i,j)))loss+=.75*v*v;}}
 const x=list.reduce((s,a)=>s+(a.left+a.right)/2,0)/items.length,y=list.reduce((s,a)=>s+(a.top+a.bottom)/2,0)/items.length;loss+=.018*((x-.5)**2+(y-.5)**2);const obs=list.map(({mask,...rest})=>rest);return {loss,obs,pairs,receipts,nesting,allRelationsEstablished:receipts.every(r=>r.established)&&obs.every(a=>a.visibility>.50&&a.sourceAreaRatio>.90)};}
 function propose(layout,obs,model,w,h,gain,turn,locked=new Set()){const p=layout.map(s=>({...s})),near=overlaps(model),sign=(x,i)=>Math.abs(x)<.012?(i%2?.014:-.014):x;
 const move=(i,j,dx,dy)=>{const a=locked.has(i)?0:locked.has(j)?1:.5,b=locked.has(j)?0:locked.has(i)?1:.5;p[i].x-=dx*a;p[j].x+=dx*b;p[i].y-=dy*a;p[j].y+=dy*b;};const obsList=obs.obs;
 for(const r of model.constraints){const extended=CVConstraintGraph.measure(r,obsList);if(extended){CVConstraintGraph.propose(extended,p,locked,gain);continue;}const a=obsList[r.x],b=obsList[r.y],k=pair(r.x,r.y),touch=near.has(k);if(!touch&&(r.op==='left'||r.op==='above')&&locked.has(r.x)!==locked.has(r.y)){const horizontal=r.op==='left',free=locked.has(r.x)?r.y:r.x,ref=locked.has(r.x)?a:b,v=obsList[free],extent=horizontal?v.right-v.left:v.bottom-v.top,open=locked.has(r.x)?1-(horizontal?ref.right:ref.bottom):(horizontal?ref.left:ref.top),space=open-(horizontal?.052:.056)-.025;if(space>0&&extent>space)p[free].scale*=cl(.97*space/extent,.56,1);}
 if(r.op==='inside-aperture'){
  const fit=obs.nesting.get(r.x+':'+r.y);if(fit&&fit.fraction<.975&&!locked.has(r.x)){
   p[r.x].x+=fit.dx*Math.min(1,gain);p[r.x].y+=fit.dy*Math.min(1,gain);p[r.x].scale*=cl(fit.shrink*.96,.34,1);
  }else if(fit&&fit.fraction<.975&&!locked.has(r.y)){
   p[r.y].x-=fit.dx*Math.min(1,gain);p[r.y].y-=fit.dy*Math.min(1,gain);p[r.y].scale/=Math.max(.78,Math.pow(fit.shrink,.28));
  }
 }
 if(r.op==='left'){const d=(touch?.085:.049)-(touch?b.cx-a.cx:b.left-a.right);if(d>0)move(r.x,r.y,gain*d,0);}if(r.op==='above'){const d=(touch?.09:.051)-(touch?b.cy-a.cy:b.top-a.bottom);if(d>0)move(r.x,r.y,0,gain*d);}if(r.op==='larger'){const actual=Math.sqrt(a.count/b.count);if(actual<1.23){const f=Math.pow(1.23/actual,.42*gain);p[r.x].scale*=f;p[r.y].scale/=f;}}if(r.op==='behind'||r.op==='overlap'){const o=obs.pairs[k];if(o<.15||o>.45){const dx=sign(b.cx-a.cx,turn+r.x),dy=sign(b.cy-a.cy,r.y),rate=o<.15?-.40*gain:.38*gain;move(r.x,r.y,dx*rate,dy*rate);}}}
 for(let i=0;i<p.length;i++){const a=obsList[i];for(let j=i+1;j<p.length;j++){const b=obsList[j],k=pair(i,j),o=obs.pairs[k];if(!near.has(k)&&o>.04){const dx=sign(b.cx-a.cx,j),dy=sign(b.cy-a.cy,i),l=Math.hypot(dx,dy);move(i,j,gain*dx/l*o*.15,gain*dy/l*o*.15);}}
 const M=Math.min(w,h),o=p[i],inset=model.constraints.some(r=>r.x===i&&r.op==='inside-aperture');
 o.scale=cl(o.scale,inset?.019:.15,.65);
 const ratio=(a.right-a.left)/(a.bottom-a.top)*w/h,rx=o.scale*M/(2*w)*Math.min(1,ratio),ry=o.scale*M/(2*h)*Math.min(1,1/ratio);o.x=cl(o.x,rx+.025,1-rx-.025);o.y=cl(o.y,ry+.025,1-ry-.025);}return p;}
 function seeded(t){let n=2166136261;for(let c of t){n^=c.codePointAt(0);n=Math.imul(n,16777619);}return ()=>{n=Math.imul(n,1664525)+1013904223|0;return(n>>>0)/4294967296;};}
 async function compose(input,host,options={}){if(!host?.isConnected)throw Error('A connected local render surface is required.');const src=input.source,brief=input.brief;if(typeof brief!=='string'||brief.length>4096||!Array.isArray(src.assets)||!src.assets.length||src.assets.length>6)throw Error('Provide 1–6 named original raster sources and a bounded description.');const prior=options.prior||null;if(prior&&prior.assets!==src.assets)throw Error('Original source identity changed; start a new composition.');const pins=await Promise.all(src.assets.map(async a=>{if(typeof a?.png!=='string'||a.png.length>180000)throw Error('Bounded original embedded PNG required.');return{name:a.name,originalPngSha256:[...new Uint8Array(await crypto.subtle.digest('SHA-256',Uint8Array.from(atob(a.png),c=>c.charCodeAt(0))))].map(v=>v.toString(16).padStart(2,'0')).join('')};}));if(prior&&JSON.stringify(prior.pins)!==JSON.stringify(pins))throw Error('Original source bytes changed during visual revision.');const items=prior?prior.items:[];if(!prior)for(const a of src.assets)items.push(await acquire(a));const model=options.revision?modelOf(options.revision.constraints,items.map(x=>x.name.toLowerCase())):prior?prior.model:read(options.relationText??brief,items);
 const locked=new Set(options.revision?.locked||[]),footprint=new Set(options.revision?.affected||[]),basis=prior?.layout;
 const w=cl(Math.floor(options.width||host.getBoundingClientRect().width),280,1344),aspect=/\b(square|album cover)\b/i.test(brief)?1:/\b(portrait|tall poster)\b/i.test(brief)?.82:1.55,h=Math.round(w/aspect);const rng=seeded(brief+items.map(v=>v.name).join('|'));let best=null;const log=[];
 const trial=(layout,stage)=>{const a=assess(items,layout,model,w,h);if(basis){a.movement=layout.reduce((sum,o,j)=>sum+(footprint.has(j)?.03:.5)*((o.x-basis[j].x)**2+(o.y-basis[j].y)**2+.3*(o.scale-basis[j].scale)**2),0);a.loss+=a.movement;}log.push({stage,loss:round(a.loss),allRelationsEstablished:a.allRelationsEstablished});if(!best||a.allRelationsEstablished&&!best.a.allRelationsEstablished||a.allRelationsEstablished===best.a.allRelationsEstablished&&a.loss<best.a.loss)best={layout,a,index:log.length-1};return a;};
 for(let restart=0;restart<cl(options.layoutRestarts||3,1,3);restart++){let current=basis&&restart===0?basis.map(x=>({...x})):items.map((_,j)=>{const inner=model.constraints.some(r=>r.x===j&&r.op==='inside-aperture'),outer=model.constraints.some(r=>r.y===j&&r.op==='inside-aperture');
 return{x:.5+(rng()-.5)*.24,y:.5+(rng()-.5)*.24,scale:inner?.14:outer?.56:cl(.38+(rng()-.5)*.1-.018*(items.length-3),.20,.52)};});if(basis)for(const j of locked)current[j]={...basis[j]};let a=trial(current,basis&&restart===0?'retained-scene-layout':'initial-layout');for(let turn=0;turn<cl(options.layoutTurns||(basis?26:15),6,basis?26:15);turn++){const test=propose(current,a,model,w,h,turn<10?1.12:.64,turn,locked);if(basis)for(const j of locked)test[j]={...basis[j]};const out=trial(test,'pixel-directed-layout');current=test;a=out;if(a.allRelationsEstablished&&a.loss<.0001)break;}}
 const dark=/\b(dark|midnight|nocturnal)\b/i.test(brief),warm=/\b(warm|paper|editorial|journal)\b/i.test(brief);
 const rgb=hex=>[1,3,5].map(i=>parseInt(hex.slice(i,i+2),16)),pigments=items.flatMap(v=>v.palette).map(rgb),preferred=rgb(dark?'#191F25':warm?'#FAF4E9':'#F3F4F2');
 const grounds=[];for(let lum of (dark?[15,22,29,36]:[248,239,229,217,204,192,181,168]))for(let tint of (warm?[[4,0,-8],[4,-2,-12],[2,-7,-4]]:[[0,0,0],[-8,1,7],[6,-4,1],[-3,5,-4],[2,1,-7]])){const c=tint.map(t=>cl(lum+t,0,255)),dist=(a,b)=>Math.max(...a.map((v,i)=>Math.abs(v-b[i]))),min=Math.min(...pigments.map(v=>dist(v,c))),penalty=3*Math.max(0,49-min)**2+.012*dist(c,preferred)**2;grounds.push({hex:'#'+c.map(v=>v.toString(16).padStart(2,'0')).join(''),minimumPigmentChannelSeparation:min,penalty});}
 grounds.sort((a,b)=>a.penalty-b.penalty);
 if(typeof options.fixedBackground==='string'&&/^#[a-f0-9]{6}$/i.test(options.fixedBackground)){
  const c=rgb(options.fixedBackground),min=Math.min(...pigments.map(v=>Math.max(...v.map((q,i)=>Math.abs(q-c[i])))));
  // A multi-view artifact may retain the overview's exact backdrop. A
  // subset of the same original pigments cannot demand weaker separation.
  const required=Number.isFinite(options.fixedBackgroundMinimum)?Math.max(0,Math.min(49,options.fixedBackgroundMinimum)):Math.min(49,grounds[0].minimumPigmentChannelSeparation);
  if(min+1e-6>=required)grounds.unshift({hex:options.fixedBackground,minimumPigmentChannelSeparation:min,penalty:0,retainedArtifactBackground:true});
 }
 const bg=grounds[0].hex,title=src.title||'Source-grounded visual composition',s=el('svg',{xmlns:'http://www.w3.org/2000/svg',width:w,height:h,viewBox:'0 0 '+w+' '+h,role:'img','aria-label':title});s.append(el('title',{},title),el('desc',{},brief),el('rect',{x:0,y:0,width:w,height:h,fill:bg}));
 for(const j of model.order){const a=items[j],m=matrix(a,best.layout[j],w,h),g=el('g',{'data-subject':a.name,'aria-label':a.name,transform:'matrix('+[m.f,0,0,m.f,m.x,m.y].join(' ')+')'});g.append(el('title',{},a.name));for(const reg of a.regions)g.append(el('path',{d:reg.d,fill:reg.fill,'fill-rule':'evenodd'}));s.append(g);}
 host.replaceChildren(s);const cap=document.createElement('figcaption'),tt=document.createElement('strong');tt.textContent=title;cap.append(tt);const p=document.createElement('p');p.textContent=src.caption||items.map(v=>v.name).join(' · ');cap.append(p);host.append(cap);
 const report={kind:'learned-source-scene',encoding:'original-raster-to-vector-spatial-assembly',originalBrief:brief,originalAssetIntegrityPins:pins,sourceVocabulary:items.map(v=>({name:v.name,originalSize:[v.w,v.h],foregroundPixels:v.pixels,segmentationEvidence:v.source,qualifiedGeneratedVectorBasis:v.sourceVectorQualification,acquiredPalette:v.palette,originalBounds:v.bounds,acquiredRegions:v.regions.length})),requestedRelations:model.constraints,realRasterObservation:best.a.obs,sourceRelationVerification:best.a.receipts,actualLayerOrder:model.order.map(i=>items[i].name),groundAgainstActualPigments:grounds[0],attempts:log,selected:best.index,initialLoss:log[0].loss,measuredLossReduction:round(log[0].loss-best.a.loss),passMeasuredConstraints:best.a.allRelationsEstablished,originalPixelsPreservedVerbatim:false,originalSubjectsIndependentlyRecognized:false,sourceLabelsSupplied:true,professionalQualityEstablished:false,externalModelUsed:false};const history=prior?.history||[];report.retainedRevision=options.revision?{previousRevision:history.length,revision:history.length+1,sourceVocabularyReusedWithoutReacquisition:true,removed:options.revision.removed,added:options.revision.added,explicitlyLocked:[...locked].map(i=>items[i].name),unmentionedConstraintsPreserved:options.revision.survivors}:null;
 const session={assets:src.assets,pins,items,model,layout:best.layout,history:options.revision?[...history,options.revision.original]:history};return {svg:s,model:{title},report,session};}return{read,modelOf,compose};
})();
