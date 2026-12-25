// Abstract visual construction, not a catalog of finished illustrations.
// A natural-language brief constrains a continuous vector field. Generated
// strokes are assessed on rendered pixels; the next field changes in response.
const CVArt=(()=>{
 const ns='http://www.w3.org/2000/svg',tau=2*Math.PI,cl=(x,a,b)=>Math.max(a,Math.min(b,x)),fmt=x=>+x.toFixed(2);
 const el=(n,a={},text=null)=>{const x=document.createElementNS(ns,n);for(const [k,v]of Object.entries(a))x.setAttribute(k,String(v));if(text!==null)x.textContent=text;return x;};
 const rnd=seed=>()=>{seed=(seed+0x6D2B79F5)|0;let z=Math.imul(seed^(seed>>>15),1|seed);z=z+Math.imul(z^(z>>>7),61|z)^z;return((z^(z>>>14))>>>0)/4294967296;};
 function hash(t){let n=2166136261;for(const c of t){n=Math.imul(n^c.codePointAt(0),16777619)>>>0;}return n;}
 const axes=[
  ['energy',/\b(quiet|calm|gentle|still|meditative|soft|serene|restrained)\b/g,/\b(urgent|intense|energetic|electric|restless|explosive|dynamic|violent|frenetic)\b/g],
  ['curve',/\b(angular|faceted|fractured|shards?|jagged|sharp|geometric|splinters?)\b/g,/\b(flowing|fluid|ribbons?|streams?|flow|curving|curves|soft|organic|sweeping)\b/g],
  ['temperature',/\b(icy|cool|cold|blue|indigo|teal|frost|glacial)\b/g,/\b(warm|amber|copper|coral|ember|dusk|gold|ochre|sunset)\b/g],
  ['tone',/\b(nocturnal|dark|midnight|night|black|deep)\b/g,/\b(bright|pale|light|daylight|airy|ivory)\b/g],
  ['density',/\b(sparse|spare|minimal|isolated|restrained|open)\b/g,/\b(dense|crowded|layered|overlapping|many|concentrated)\b/g],
  ['contrast',/\b(muted|hushed|faint|subtle|low contrast)\b/g,/\b(vivid|bold|striking|high contrast|crisp)\b/g]
 ];
 function meaning(q){
  if(!q||typeof q.brief!=='string'||q.brief.length>4096)throw Error('Provide a bounded original visual brief.');
  const s=q.source||{},text=q.brief.toLowerCase(),constraints={},proof={};if(!/\b(abstract|nonfigurative|nonrepresentational)\b|non[- ](?:figurative|representational)/i.test(text))throw Error('This renderer needs an explicitly abstract brief; it cannot establish a likeness or draw an arbitrary subject.');
  for(const [key,minus,plus]of axes){const a=text.match(minus)||[],b=text.match(plus)||[];proof[key]={low:a,high:b};constraints[key]=cl(.5+.32*(b.length-a.length),.07,.93);}
  const neg=text.match(/(?:negative space|empty space|blank space|open space|whitespace|breathing room)(?:\s+\w+){0,4}?\s+(left|right|top|bottom)\b|\b(left|right|top|bottom)(?:\s+(?:side|half|third|edge|area))?\s+(?:empty|open|blank|quiet|clear)\b/i);
  const reserve=neg?(neg[1]||neg[2]):null;
  const motion=text.match(/(?:from\s+(?:the\s+)?(?:lower|bottom)[ -]left\s+(?:to|toward|towards)\s+(?:the\s+)?(?:upper|top)[ -]right|ris(?:e|ing)\s+(?:toward|towards|to)\s+(?:the\s+)?(?:upper|top)[ -]right|(?:upward|rising|ascending)[ -]diagonal|north[- ]?east)/)?-.7:text.match(/(?:falling|descending|downward)[ -]diagonal|south[- ]?east/)?+.7:text.match(/\b(vertical|upward|upwards|ascending|rising)\b/)?-Math.PI/2:text.match(/\b(horizontal|horizontal sweep|sideways|across)\b/)?0:null;
  const c={energy:.5,curve:.55,temperature:.6,tone:.68,density:.48,contrast:.6};for(const k of Object.keys(c))if(proof[k].low.length||proof[k].high.length)c[k]=constraints[k];const fx=reserve==='right'?.30:reserve==='left'?.70:.5,fy=reserve==='top'?.70:reserve==='bottom'?.30:.5;
  return {brief:q.brief,title:typeof s.title==='string'?s.title.slice(0,200):'Abstract composition',caption:typeof s.caption==='string'?s.caption.slice(0,320):'',c,reserve,motion,fx,fy,proof:{...proof,reservedRegionPhrase:neg?.[0]||null,orientationInRadians:motion},kind:'abstract-art',seed:hash(q.brief+'|'+(s.title||''))};
 }
 function hsl(h,s,l){return 'hsl('+fmt((h+360)%360)+','+fmt(s)+'%,'+fmt(l)+'%)';}
 function plan(m){return {x:.49,y:.49,sx:.28,sy:.30,amplitude:.17,ink:.37,alpha:.76,angle:m.motion??-.21,density:m.c.density,temperature:m.c.temperature,entropy:0};}
 function pathString(pts,curve){let d='M'+fmt(pts[0].x)+','+fmt(pts[0].y);for(let i=1;i<pts.length;i++){const a=pts[i-1],b=pts[i],pr=pts[Math.max(0,i-2)],nx=pts[Math.min(pts.length-1,i+1)];d+='C'+fmt(a.x+(b.x-pr.x)*curve/6)+','+fmt(a.y+(b.y-pr.y)*curve/6)+' '+fmt(b.x-(nx.x-a.x)*curve/6)+','+fmt(b.y-(nx.y-a.y)*curve/6)+' '+fmt(b.x)+','+fmt(b.y);}return d;}
 function field(m,p,w,h,variant){const random=rnd(m.seed^(variant*2654435761)),c=m.c,light=c.tone>=.48;
  const hue=p.temperature<.5?205+(p.temperature-.24)*-76:21+(p.temperature-.65)*35,bg=hsl(hue+(light?9:-18),light?30:24,light?96:11),pixelSeed=hash(bg);
  const svg=el('svg',{xmlns:ns,width:w,height:h,viewBox:'0 0 '+w+' '+h,role:'img','aria-label':m.title});svg.append(el('title',{},m.title),el('desc',{},'An original abstract composition. '+m.brief),el('rect',{x:0,y:0,width:w,height:h,fill:bg}));
  const defs=el('defs');svg.append(defs);const group=el('g',{'data-art-field':'true'});svg.append(group);
  const n=Math.round(17+34*p.density+13*c.energy), angle=p.angle, scale=Math.min(w,h),theta=angle;
  const primary=hue,minor=primary+(p.temperature>.5?-21:24),opposite=primary+(p.temperature>.5?149:151);
  const sat=36+c.contrast*43;const pl=light?55-31*(p.ink+c.contrast*.35):43+32*(p.ink+c.contrast*.4);
  const centerX=p.x*w,centerY=p.y*h, major=Math.sqrt(w*w+h*h);
  const normal=()=>cl((random()+random()+random()-1.5)/.83,-1.7,1.7);
  const basephase=random()*tau, knots=5+Math.round(c.curve*3), adjust=variant%3;
  for(let i=0;i<n;i++){
   const k=i/(n-1),lane=normal(),along=normal(),material=random(),drift=lane+p.entropy*along*.15;
   const near=random()*.48+.48, len=(.16+.44*near+.07*(1-c.density))*major,wide=(.0035+.013*Math.pow(random(),2)+.003*c.energy)*scale;
   // Position comes from one common field. The derivative determines each
   // stroke normal, so bends, facets, taper and linework remain coherent.
   const cx=centerX+Math.cos(theta)*along*w*p.sx*.50-Math.sin(theta)*lane*w*p.sx*.67,cy=centerY+Math.sin(theta)*along*h*p.sy*.50+Math.cos(theta)*lane*h*p.sy*.67;
   const l=[],r=[],mid=[];for(let j=0;j<=knots;j++){const t=j/knots-.5,u=t+.5;
    const wave=((Math.sin(t*5+basephase+drift*.93)-Math.sin(basephase+drift*.93))*.67+Math.sin(t*8+drift*.33+adjust)*.23)*p.amplitude*scale;
    const fragment=(1-c.curve)*((j%2?1:-1)*.025*scale)*(1+.23*lane);
    const x=cx+Math.cos(theta)*t*len-Math.sin(theta)*(wave+fragment),y=cy+Math.sin(theta)*t*len+Math.cos(theta)*(wave+fragment),thick=wide*Math.pow(Math.sin(Math.PI*u),.6)*(.58+.42*material);
    const d=p.amplitude*scale*(3.35*Math.cos(t*5+basephase+drift*.93)+1.84*Math.cos(t*8+drift*.33+adjust)),dx=Math.cos(theta)*len-Math.sin(theta)*d,dy=Math.sin(theta)*len+Math.cos(theta)*d,mag=Math.hypot(dx,dy)||1;
    mid.push({x,y});l.push({x:x-dy/mag*thick,y:y+dx/mag*thick});r.push({x:x+dy/mag*thick,y:y-dx/mag*thick});}
   const pigment=material>.90?opposite:material>.61?minor:primary,lc=cl(pl+(material-.5)*18,16,85),color=hsl(pigment,sat*(material>.88?.54:1),lc);
   // Sparse fine traces are sibling paths derived from live geometry; no assets.
   if(i%4===0)group.append(el('path',{d:pathString(mid,c.curve),fill:'none',stroke:color,'stroke-width':fmt(scale*(.0011+.0018*random())),'stroke-opacity':fmt(p.alpha),'stroke-linecap':'round'}));
   else{const rev=r.reverse();group.append(el('path',{d:pathString(l,c.curve)+'L'+fmt(rev[0].x)+','+fmt(rev[0].y)+pathString(rev,c.curve).replace(/^M[^C]+/, '')+'Z',fill:color,'fill-opacity':fmt(p.alpha*(.66+.34*random()))}));}}
  return svg;
 }
 // Pixel-domain features; no access to vector path coordinates, intent labels
 // or sampled parameters. Image decode must actually succeed to emit a result.
 async function observe(svg,reserve){const w=156,h=Math.max(80,Math.round(w*(+svg.getAttribute('height'))/(+svg.getAttribute('width'))));const cv=document.createElement('canvas');cv.width=w;cv.height=h;const cx=cv.getContext('2d',{willReadFrequently:true});const u=URL.createObjectURL(new Blob([new XMLSerializer().serializeToString(svg)],{type:'image/svg+xml'}));try{const im=new Image();im.src=u;await im.decode();cx.drawImage(im,0,0,w,h);}finally{URL.revokeObjectURL(u);}
 const pix=cx.getImageData(0,0,w,h).data,at=(x,y)=>(y*w+x)*4;const a=at(0,0);
 // Use modal perimeter color: a correct field may intentionally cross a corner.
 const freq=new Map();for(let x=0;x<w;x++){for(const y of [0,h-1]){const i=at(x,y),z=pix[i]*65536+pix[i+1]*256+pix[i+2];freq.set(z,(freq.get(z)||0)+1);}}for(let y=0;y<h;y++)for(const x of [0,w-1]){const i=at(x,y),z=pix[i]*65536+pix[i+1]*256+pix[i+2];freq.set(z,(freq.get(z)||0)+1);}
 const mode=[...freq].sort((a,b)=>b[1]-a[1])[0][0],bg=[mode>>>16,(mode>>>8)&255,mode&255];let mass=0,mx=0,my=0,neg=0,zone=0,cnt=0,tmp=0,abs=0;
 const weights=new Float32Array(w*h),lum=new Float32Array(w*h);
 for(let y=0;y<h;y++)for(let x=0;x<w;x++){const i=at(x,y),r=pix[i],g=pix[i+1],b=pix[i+2],z=Math.sqrt(((r-bg[0])**2+(g-bg[1])**2+(b-bg[2])**2)/3)/255;lum[y*w+x]=(.2126*r+.7152*g+.0722*b)/255;const ink=Math.max(0,z-.045);weights[y*w+x]=ink;
 const inZ=reserve==='left'?x/w<.29:reserve==='right'?x/w>.71:reserve==='top'?y/h<.29:reserve==='bottom'?y/h>.71:false;if(inZ)zone++;
 if(ink>.07){cnt++;if(inZ)neg++;}mass+=ink;mx+=ink*(x+.5)/w;my+=ink*(y+.5)/h;tmp+=ink*(r-b)/255;abs+=ink*Math.abs(r-b)/255;}
 let gxx=0,gxy=0,gyy=0;for(let y=1;y<h-1;y++)for(let x=1;x<w-1;x++){const i=y*w+x,dx=lum[i+1]-lum[i-1],dy=lum[i+w]-lum[i-w];gxx+=dx*dx;gyy+=dy*dy;gxy+=dx*dy;}const principal=.5*Math.atan2(2*gxy,gxx-gyy)+Math.PI/2;
 return {cx:mx/(mass||1),cy:my/(mass||1),reserveInk:neg/(zone||1),coverage:cnt/(w*h),temperature:tmp/(abs||1),angle:principal,anisotropy:Math.hypot(gxx-gyy,2*gxy)/(gxx+gyy||1),raster:[w,h],rasterObserved:true};}
 const angleGap=(a,b)=>.5*Math.atan2(Math.sin(2*(a-b)),Math.cos(2*(a-b)));
 function targets(m){const c=m.c;return {cx:m.fx,cy:m.fy,coverage:.12+.14*c.density+.04*c.energy,reserveInk:.018,temperature:(c.temperature-.5)*1.8,angle:m.motion};}
 function cost(o,t,m){const pos=5*((o.cx-t.cx)**2+(o.cy-t.cy)**2),empty=m.reserve?5*Math.max(0,o.reserveInk-t.reserveInk)**1.4:0,ink=4*(o.coverage-t.coverage)**2,temp=.10*(o.temperature-t.temperature)**2,dir=t.angle===null?0:.65*angleGap(o.angle,t.angle)**2+.12*Math.max(0,.35-o.anisotropy);return pos+empty+ink+temp+dir;}
 function update(p,o,t,m,gain){const n={...p};n.x=cl(p.x+gain*(t.cx-o.cx),-.12,1.12);n.y=cl(p.y+gain*(t.cy-o.cy),-.12,1.12);n.density=cl(p.density+gain*2.7*(t.coverage-o.coverage),.05,1);if(m.reserve&&o.reserveInk>.025){const d=.2+Math.min(.4,o.reserveInk);if(['left','right'].includes(m.reserve))n.sx=cl(p.sx*(1-gain*d),.12,.4);else n.sy=cl(p.sy*(1-gain*d),.12,.4);}
 if(t.angle!==null){n.angle=p.angle+gain*angleGap(t.angle,o.angle);n.amplitude=cl(p.amplitude*(1-.45*gain),.014,.24);}
 n.temperature=cl(p.temperature+gain*.12*(t.temperature-o.temperature),.1,.9);return n;}
 async function compose(input,host,options={}){if(!host?.isConnected)throw Error('Connected visual output surface required.');const m=meaning(input),w=cl(Math.floor(options.width||host.getBoundingClientRect().width),280,1344),aspect=/\b(portrait|vertical poster|tall cover)\b/i.test(m.brief)?.84:/\b(square|album cover)\b/i.test(m.brief)?1:1.55,h=Math.round(w/aspect),t=targets(m);const first=plan(m),log=[];let best=null;
 async function tryIt(p,variant,parent,stage){const svg=field(m,p,w,h,variant),pixels=await observe(svg,m.reserve),loss=cost(pixels,t,m);const r={index:log.length,variant,parent,stage,loss,pixels};log.push(r);if(!best||loss<best.loss){best={...r,p,svg};}}
 await tryIt(first,0,null,'initial');for(let gen=1;gen<=3;gen++){const prev=best;const tight=update(prev.p,prev.pixels,t,m,.90),soft=update(prev.p,prev.pixels,t,m,.48);await tryIt(tight,prev.variant,prev.index,'pixel-correction');await tryIt(soft,(prev.variant+gen)%11,prev.index,'alternate-field');}
 const svg=best.svg;host.replaceChildren(svg);const cap=document.createElement('figcaption');const title=document.createElement('strong');title.textContent=m.title;cap.append(title);if(m.caption){const p=document.createElement('p');p.textContent=m.caption;cap.append(p);}host.append(cap);
 return {svg,model:m,report:{kind:m.kind,sourceObjective:m.brief,sourceEvidence:m.proof,encoding:'source-constrained-vector-field',pixelTargets:t,attempts:log,selected:best.index,actualPixels:best.pixels,measuredLossReduction:log[0].loss-best.loss,actualRasterFeedbackUsed:true,abstractOnly:true,figurativeIdentityEstablished:false,externalModelUsed:false,userFacingProfessionalQualityEstablished:false}};
 }
 return {meaning,compose};
})();
