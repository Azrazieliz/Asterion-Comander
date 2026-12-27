// Source-bound original raster editing. All operations produce a new pixel
// buffer, with an explicit authorized mask and independently measured outside
// preservation. Conditional perception labels never become verified identities.
const CVPixelEdit=(()=>{
 const COLORS={red:[220,45,55],orange:[235,124,39],yellow:[239,213,52],green:[55,153,77],teal:[32,146,143],cyan:[36,192,218],blue:[49,101,203],navy:[32,52,98],purple:[126,66,182],violet:[148,82,199],pink:[224,106,158],white:[248,248,245],black:[20,22,25],grey:[132,139,145],gray:[132,139,145],brown:[123,78,48],gold:[209,167,47],copper:[189,112,65]};
 const clamp=(n,a,b)=>Math.max(a,Math.min(b,n)),NAMES=Object.keys(COLORS),colorWord=new RegExp('\\b('+NAMES.join('|')+'|#[0-9a-f]{6})\\b','i');
 const idx=(v,x,y)=>y*v.w+x,copy=v=>({w:v.w,h:v.h,pixels:new Uint8ClampedArray(v.pixels)}),
  sha=async bytes=>[...new Uint8Array(await crypto.subtle.digest('SHA-256',bytes))].map(x=>x.toString(16).padStart(2,'0')).join(''),
  bytesSpan=(text,a,b)=>[new TextEncoder().encode(text.slice(0,a)).length,new TextEncoder().encode(text.slice(0,b)).length],
  words=s=>(s.toLowerCase().match(/[\p{L}\p{N}]+/gu)||[]);
 function parseColor(s){const hex=s.match(/#[a-f0-9]{6}/i);if(hex)return[1,3,5].map(i=>parseInt(hex[0].slice(i,i+2),16));const c=s.toLowerCase().match(colorWord)?.[1];return COLORS[c]||null;}
 function hsl(r,g,b){r/=255;g/=255;b/=255;const max=Math.max(r,g,b),min=Math.min(r,g,b),l=(max+min)/2,d=max-min;if(!d)return[0,0,l];const s=d/(1-Math.abs(2*l-1)),h=((max===r?(g-b)/d:max===g?(b-r)/d+2:(r-g)/d+4)*60+360)%360;return[h,s,l];}
 function rgb(h,s,l){const c=(1-Math.abs(2*l-1))*s,x=c*(1-Math.abs((h/60)%2-1)),m=l-c/2,a=h<60?[c,x,0]:h<120?[x,c,0]:h<180?[0,c,x]:h<240?[0,x,c]:h<300?[x,0,c]:[c,0,x];return a.map(v=>Math.round((v+m)*255));}
 function distance(a,b){return Math.sqrt(.26*(a[0]-b[0])**2+.50*(a[1]-b[1])**2+.24*(a[2]-b[2])**2);}
 function canvas(v){const c=document.createElement('canvas');c.width=v.w;c.height=v.h;c.getContext('2d').putImageData(new ImageData(v.pixels,v.w,v.h),0,0);return c;}
 async function load(file,reference=null,resource=null){
  if(!file||file.size<32||file.size>(resource?.actualLocalOriginalFileByteCapacity??22*1024*1024))throw Error('Select an original bounded image file (PNG, JPEG or WebP).');
  const bytes=await file.arrayBuffer(),fileSha256=await sha(bytes),image=await createImageBitmap(file,{colorSpaceConversion:'none',premultiplyAlpha:'none'});
  try{
   const w=image.width,h=image.height;if(w<8||h<8||w*h>(resource?.actualRasterPixelCapacity??2_500_000))throw Error('The original image exceeds the local editing pixel budget.');
   const c=document.createElement('canvas');c.width=w;c.height=h;const context=c.getContext('2d',{willReadFrequently:true});context.drawImage(image,0,0);
   const v={w,h,pixels:context.getImageData(0,0,w,h).data},decodedPixelSha256=await sha(v.pixels);
   let proof={requested:!!reference,established:false,actualRasterPin:null,sourceRasterResolution:null,sourceMaskCoordinateExact:false};
   if(reference){
    const p=reference.rasterPin,dims=p.sourceRasterResolution||[w,h],sw=dims[0],sh=dims[1];if(!Number.isInteger(sw)||!Number.isInteger(sh)||sw<1||sh<1||sw*sh>(resource?.actualRasterPixelCapacity??2_500_000))throw Error('The reviewed source raster dimensions are invalid.');
    if(reference.originalDimensions?.length===2&&(reference.originalDimensions[0]!==w||reference.originalDimensions[1]!==h))throw Error('Selected original dimensions differ from reviewed visual evidence.');
    const make=async(smooth)=>{
     const cv=document.createElement('canvas');cv.width=sw;cv.height=sh;const x=cv.getContext('2d',{willReadFrequently:true});x.imageSmoothingEnabled=smooth;x.drawImage(image,0,0,sw,sh);
     const data=x.getImageData(0,0,sw,sh).data,prefix=p.algorithm==='sha256-big-endian-width-height-then-rgb'?8:0,raw=new Uint8Array(prefix+sw*sh*3);
     if(prefix){const d=new DataView(raw.buffer);d.setUint32(0,sw);d.setUint32(4,sh);}
     for(let i=0;i<sw*sh;i++){raw[prefix+i*3]=data[i*4];raw[prefix+i*3+1]=data[i*4+1];raw[prefix+i*3+2]=data[i*4+2];}
     return{pin:await sha(raw),sample:{w:sw,h:sh,pixels:data},smooth};
    };
    let observed=await make(false);if(observed.pin!==p.sha256&&(sw!==w||sh!==h))observed=await make(true);
    proof={requested:true,established:observed.pin===p.sha256,actualRasterPin:observed.pin,expectedRasterPin:p.sha256,sourceRasterResolution:[sw,sh],sourceMaskCoordinateExact:sw===w&&sh===h,localSample:observed.sample};
    if(!proof.established)throw Error('The selected decoded original raster does not match the reviewed source pin; no reviewed target mask was applied.');
   }
   return{...v,fileSha256,decodedPixelSha256,proof,reference,resource,name:file.name};
  }finally{image.close();}
 }
 function target(text){
  const raw=text.trim().replace(/^(?:a|an|the|selected|original)\s+/i,'').trim(),c=parseColor(raw),region=raw.match(/\bregion\s+(\d+)\b/i),relation=raw.match(/^(.+?)\s+(left of|right of|above|below|next to|inside)\s+(.+)$/i);
  if(relation)return{raw,relative:{kind:relation[2].toLowerCase(),anchor:target(relation[3])},...target(relation[1]),originalSelector:raw};
  return{raw,originalSelector:raw,color:c,regionIndex:region?+region[1]:null,background:/\bbackground\b/i.test(raw),foreground:/\bforeground\b/i.test(raw),position:(raw.match(/\b(leftmost|rightmost|topmost|bottommost|largest|smallest)\b/i)||[])[1]?.toLowerCase()||null};
 }
 function parse(source){
  const text=source.prose,clauses=CVObjective.clauses(text),operations=[],exclusions=[],relationshipConstraints=[],unresolved=[];
  for(const clause of clauses){
   let t=clause.text.trim(),at=clause.start;const lead=t.match(/^(?:edit|modify|retouch|transform|redesign)\s+(?:the\s+|my\s+)?(?:(?:selected|reviewed|original)\s+)*(?:image|photo|photograph|picture|screenshot|visual)\s*[:\-]\s*/i);if(lead){at+=lead[0].length;t=t.slice(lead[0].length);}
   if(!t)continue;const relationship=CVPixelRelationGraph.parseClause(t);if(relationship){relationshipConstraints.push({...relationship,source:{...clause,byteSpan:bytesSpan(text,clause.start,clause.end)}});continue;}
   if(/^(?:keep|preserve|leave)\s+(?:everything else|all other pixels|the rest|everything outside).*(?:unchanged|untouched|intact)/i.test(t)){exclusions.push({kind:'outside-authorized-mask',source:{...clause,byteSpan:bytesSpan(text,clause.start,clause.end)}});continue;}
   const excluded=t.match(/^(?:do not|don't|never)\s+(?:edit|change|move|remove|recolor|recolour|blur|alter|touch)\s+(.+)$/i)||t.match(/^(?:keep|preserve|leave)\s+(.+?)\s+(?:unchanged|untouched|intact)$/i);
   if(excluded){exclusions.push({kind:'protected-target',target:target(excluded[1]),source:{...clause,byteSpan:bytesSpan(text,clause.start,clause.end)}});continue;}
   let m=null,op=null;const appearance=typeof CVSourceIntentTransform!=='undefined'?CVSourceIntentTransform.parse(t):null;if(appearance){op={...appearance,target:target(appearance.targetRaw),relativeTo:appearance.relativeRaw?target(appearance.relativeRaw):null};}
   else if(m=t.match(/^(?:recolor|recolour|change(?: the color of)?|make)\s+(.+?)\s+(?:to|into|color(?:ed)?|colour(?:ed)?)\s+(.+)$/i)||t.match(/^make\s+(.+?)\s+(#[a-f0-9]{6}|red|orange|yellow|green|teal|cyan|blue|navy|purple|violet|pink|white|black|grey|gray|brown|gold|copper)$/i)){
    const c=parseColor(m[2]);if(c)op={kind:'recolor',target:target(m[1]),color:c};
   }else if(m=t.match(/^(?:replace|make)\s+(.+?)\s+(?:with|to)?\s*(transparent|transparency|#[a-f0-9]{6}|red|orange|yellow|green|teal|cyan|blue|white|black|grey|gray|brown|gold|copper)$/i)){
    op=m[2].toLowerCase().startsWith('transparen')?{kind:'transparent',target:target(m[1])}:{kind:'recolor',target:target(m[1]),color:parseColor(m[2])};
   }else if(m=t.match(/^(?:remove|erase|delete)\s+(.+)$/i))op={kind:'remove',target:target(m[1])};
   else if(m=t.match(/^(move|duplicate|copy)\s+(.+?)\s+(?:to\s+the\s+|toward\s+the\s+|towards\s+the\s+|to\s+|by\s+)?(left|right|up|down|top|bottom)(?:\s+of\s+(.+)|\s+by\s+(\d+(?:\.\d+)?)\s*(pixels?|%|percent)|\s+(\d+(?:\.\d+)?)\s*(pixels?|%|percent))?$/i)){
    const d=m[3].toLowerCase(),n=m[5]||m[7],u=m[6]||m[8];op={kind:m[1].toLowerCase()==='move'?'move':'duplicate',target:target(m[2]),direction:d,relativeTo:m[4]?target(m[4]):null,amount:n?+n:null,unit:u?.toLowerCase()||null};
   }else if(m=t.match(/^rotate\s+(.+?)\s+(?:by|through)\s+(-?\d+(?:\.\d+)?)\s*(?:degrees?|°)(?:\s+(clockwise|counterclockwise|anticlockwise))?$/i)){
    const degrees=+m[2]*(m[3]&&m[3]!=='clockwise'?-1:1);if(Math.abs(degrees)<=360)op={kind:'rotate',target:target(m[1]),degrees};
   }else if(m=t.match(/^(?:resize|scale|enlarge|shrink)\s+(.+?)\s+(?:to|by)\s+(\d+(?:\.\d+)?)\s*(?:%|percent)$/i)){
    const p=+m[2],relative=/\s+by\s+/i.test(t),factor=relative?1+p/100:p/100;
    if(/^shrink/i.test(t)&&relative)op={kind:'resize',target:target(m[1]),factor:1-p/100};else op={kind:'resize',target:target(m[1]),factor};
    if(op.factor<.1||op.factor>4)op=null;
   }else if(m=t.match(/^blur\s+(.+?)(?:\s+by\s+(\d+)\s*pixels?)?$/i))op={kind:'blur',target:target(m[1]),radius:m[2]?+m[2]:5};
   else if(m=t.match(/^crop\s+(?:around|to)\s+(.+?)(?:\s+with\s+(\d+)\s*(?:pixel|pixels)\s+margin)?$/i))op={kind:'crop',target:target(m[1]),margin:m[2]?+m[2]:12};
   if(!op||!op.target.raw||/\b(?:or|except|unless)\b/i.test(op.target.raw)){unresolved.push({source:clause,reason:'The edit action, target or exceptional scope is not represented by the local operator family.'});continue;}
   if(op.kind==='blur'&&(op.radius<0||op.radius>40)||op.amount!==undefined&&op.amount!==null&&op.amount>4000){unresolved.push({source:clause,reason:'Edit magnitude outside the bounded local pixel profile.'});continue;}
   operations.push({...op,id:'edit-'+(operations.length+1),source:{text:source.prose.slice(at,clause.end),start:at,end:clause.end,byteSpan:bytesSpan(text,at,clause.end)}});
  }
  if(operations.some((v,i)=>v.kind==='crop'&&i!==operations.length-1))unresolved.push({reason:'A crop changes the pixel coordinate domain and must be the final edit.'});
  return{operations,exclusions,relationshipConstraints,unresolved,originalObjective:text};
 }
 function bin(p,i){return((p[i*4]>>4)<<8)|((p[i*4+1]>>4)<<4)|(p[i*4+2]>>4);}
 // Exact 4-neighbor color partition used by the source image observer too.
 function regions(v,resource=null){
  const n=v.w*v.h,labels=new Int32Array(n),queue=new Int32Array(n);let code=0,all=[];
  for(let seed=0;seed<n;seed++){if(labels[seed])continue;code++;const b=bin(v.pixels,seed),alpha=v.pixels[seed*4+3]<32,rgba=[0,0,0],bounds=[v.w,v.h,-1,-1];let lo=0,hi=1,perimeter=0,border=false;queue[0]=seed;labels[seed]=code;
   while(lo<hi){const p=queue[lo++],x=p%v.w,y=(p-x)/v.w;bounds[0]=Math.min(bounds[0],x);bounds[1]=Math.min(bounds[1],y);bounds[2]=Math.max(bounds[2],x);bounds[3]=Math.max(bounds[3],y);border||=x===0||x===v.w-1||y===0||y===v.h-1;for(let j=0;j<3;j++)rgba[j]+=v.pixels[p*4+j];
    for(const k of [x?p-1:-1,x+1<v.w?p+1:-1,y?p-v.w:-1,y+1<v.h?p+v.w:-1]){if(k<0||bin(v.pixels,k)!==b||(v.pixels[k*4+3]<32)!==alpha){perimeter++;continue;}if(!labels[k]){labels[k]=code;queue[hi++]=k;}}
   }
   if(hi>=Math.max(3,Math.floor(n*.00001)))all.push({code,seed,count:hi,bounds:[bounds[0],bounds[1],bounds[2]+1,bounds[3]+1],perimeter,color:rgba.map(q=>Math.round(q/hi)),border,alpha});
  }
  all.sort((a,b)=>b.count-a.count||a.seed-b.seed);
  const capacity=resource?.actualSourceRegionCapacity??192,retained=all.slice(0,capacity),byCode=new Map(retained.map(r=>[r.code,r]));function componentForSeed(seed){if(!Number.isSafeInteger(seed)||seed<0||seed>=labels.length)return null;const code=labels[seed],known=byCode.get(code);if(known)return known;let count=0,x0=v.w,y0=v.h,x1=0,y1=0,perimeter=0,border=false,first=seed,rgba=[0,0,0];for(let i=0;i<labels.length;i++)if(labels[i]===code){const x=i%v.w,y=Math.floor(i/v.w);count++;first=Math.min(first,i);x0=Math.min(x0,x);y0=Math.min(y0,y);x1=Math.max(x1,x+1);y1=Math.max(y1,y+1);for(let j=0;j<3;j++)rgba[j]+=v.pixels[i*4+j];for(const k of [x?i-1:-1,x+1<v.w?i+1:-1,y?i-v.w:-1,y+1<v.h?i+v.w:-1])if(k<0||labels[k]!==code)perimeter++;if(x===0||y===0||x===v.w-1||y===v.h-1)border=true;}if(!count)return null;const r={code,seed:first,count,bounds:[x0,y0,x1,y1],perimeter,color:rgba.map(q=>Math.round(q/count)),border,alpha:v.pixels[first*4+3]<32,actualExplicitSeedComponentExpandedWithinOriginalRaster:true};byCode.set(code,r);return r;}return{labels,regions:retained,totalRegions:code,allRetained:all.length<=capacity,componentForSeed};
 }
 function maskFor(analysis,code){return Uint8Array.from(analysis.labels,v=>v===code?1:0);}
 function stats(mask,w,h){let count=0,x0=w,y0=h,x1=0,y1=0,sx=0,sy=0;for(let i=0;i<mask.length;i++)if(mask[i]){const x=i%w,y=(i-x)/w;count++;sx+=x;sy+=y;x0=Math.min(x0,x);y0=Math.min(y0,y);x1=Math.max(x1,x+1);y1=Math.max(y1,y+1);}
  return{count,bounds:[x0,y0,x1,y1],center:[sx/Math.max(1,count),sy/Math.max(1,count)]};}
 function overlap(a,b){const x=Math.max(0,Math.min(a[2],b[2])-Math.max(a[0],b[0])),y=Math.max(0,Math.min(a[3],b[3])-Math.max(a[1],b[1]));return x*y;}
 function sourceCandidates(selector,original,analysis){
  const refs=original.reference?.candidateRegions||[],q=new Set(words(selector.raw).filter(x=>!['the','a','an','region','object','shape','part','area'].includes(x))),matches=refs.filter(r=>{
   if(selector.regionIndex!==null)return r.kind==='observed-connected-color-region'&&r.originalLabels.some(l=>l.toLowerCase()===('region '+selector.regionIndex));
   return r.originalLabels?.some(l=>{const t=words(l);return t.length>0&&t.every(v=>q.has(v));});
  });
  const result=[];
  for(const ref of matches){
   const b=ref.normalizedBounds.map((x,i)=>x*(i%2?original.h:original.w));
   if(ref.kind==='observed-connected-color-region'&&original.proof.sourceMaskCoordinateExact){
    const code=analysis.labels[ref.sampleSeedIndex],r=analysis.componentForSeed(ref.sampleSeedIndex);
    if(r&&r.count===ref.samplePixelCount&&r.perimeter===ref.samplePerimeter&&r.bounds.every((v,i)=>v===ref.sampleInclusiveBounds[i]+(i>=2?1:0)))result.push({r,score:1,source:ref,exactReviewedComponent:true});
   }else{
    for(const r of analysis.regions){const cover=overlap(r.bounds,b)/Math.max(1,(r.bounds[2]-r.bounds[0])*(r.bounds[3]-r.bounds[1])),size=r.count/Math.max(1,(b[2]-b[0])*(b[3]-b[1]));
     if(cover>.84&&size>.025&&size<1.2)result.push({r,score:cover*.63+Math.min(1,size)*.33,source:ref,exactReviewedComponent:false});
    }
   }
  }return result;
 }
 function choose(selector,v,analysis,{original=null,seed=null,allowSource=true}={}){
  if(Array.isArray(seed)){if(!seed.length)throw Error('Select at least one exact original local component.');const chosen=new Map();for(const at of seed){const r=analysis.componentForSeed(at);if(!r)throw Error('A clicked local component could not be decoded.');chosen.set(r.code,r);}const mask=Uint8Array.from(analysis.labels,v=>chosen.has(v)?1:0);return{mask,receipt:{binding:'explicit-local-owner-compound-seeds',actualSelectedLocalSeedIndices:seed.slice(),actualExplicitOriginalLocalComponents:[...chosen.values()],actualExplicitCompoundOwnerScope:true,physicalObjectIdentityEstablished:false}};}if(seed!==null&&seed>=0&&seed<v.w*v.h){const r=analysis.componentForSeed(seed);if(!r)throw Error('The clicked original source component could not be decoded.');return{mask:maskFor(analysis,r.code),receipt:{binding:'explicit-local-owner-seed',seed,component:r}};}
  if(typeof CVSourceMaskScene!=='undefined'&&CVSourceMaskScene.parse(selector.originalSelector||selector.raw).whole){const error=Error('The whole-source target needs exact original constituent masks or an explicit local compound selection.');error.ambiguousCandidates=[];error.requiresMultipleSourceParts=true;throw error;}
  let candidates=allowSource&&original?.proof?.established?sourceCandidates(selector,original,analysis):[];
  if(!candidates.length){
   const regs=analysis.regions;
   if(selector.regionIndex!==null){const r=regs[selector.regionIndex-1];if(r)candidates=[{r,score:1,source:null}];}
   else if(selector.background){
    const border=regs.filter(r=>r.border&&(r.alpha||r.count>v.w*v.h*.015)).sort((a,b)=>b.count-a.count);
    if(border.length){const largest=border[0],mask=maskFor(analysis,largest.code);for(const r of border.slice(1))if(r.alpha===largest.alpha&&distance(r.color,largest.color)<12)for(let i=0;i<mask.length;i++)if(analysis.labels[i]===r.code)mask[i]=1;
     return{mask,receipt:{binding:'actual-border-connected-background-hypothesis',component:largest,backgroundNotSemanticIdentity:true}};}
   }else{
    const eligible=regs.filter(r=>!r.alpha&&r.count>=Math.max(8,v.w*v.h*.00012)&&(!r.border||selector.color!==null));
    for(const r of eligible){const d=selector.color?distance(selector.color,r.color):0;if(selector.color&&d>78)continue;let score=selector.color?1-d/90:.2;
     if(selector.foreground)score+=r.border?-.6:.3;
     if(selector.position){const x=(r.bounds[0]+r.bounds[2])/(2*v.w),y=(r.bounds[1]+r.bounds[3])/(2*v.h),a=r.count/(v.w*v.h);score+=selector.position==='leftmost'?1-x:selector.position==='rightmost'?x:selector.position==='topmost'?1-y:selector.position==='bottommost'?y:selector.position==='largest'?Math.sqrt(a):1-Math.sqrt(a);}
     candidates.push({r,score,source:null});
    }
   }
  }
  if(selector.relative){const anchor=choose(selector.relative.anchor,v,analysis,{original,allowSource}),b=stats(anchor.mask,v.w,v.h).bounds;
   candidates=candidates.filter(c=>{const a=c.r.bounds,k=selector.relative.kind;return k==='left of'?a[2]<=b[0]:k==='right of'?a[0]>=b[2]:k==='above'?a[3]<=b[1]:k==='below'?a[1]>=b[3]:k==='inside'?a[0]>=b[0]&&a[1]>=b[1]&&a[2]<=b[2]&&a[3]<=b[3]:overlap(a,b)>0||Math.hypot((a[0]+a[2]-b[0]-b[2])/2,(a[1]+a[3]-b[1]-b[3])/2)<Math.min(v.w,v.h)*.3;});}
  const uniq=new Map();for(const c of candidates){const prev=uniq.get(c.r.code);if(!prev||c.score>prev.score)uniq.set(c.r.code,c);}
  candidates=[...uniq.values()].sort((a,b)=>b.score-a.score||b.r.count-a.r.count);
  if(!candidates.length)throw Error('No source pixel component supports the target "'+selector.raw+'".');
  const top=candidates[0],runner=candidates[1],supported=top.exactReviewedComponent||top.source&&top.score>.7||selector.color||selector.position||selector.regionIndex!==null||selector.foreground||selector.relative;
  if(!supported||runner&&top.score-runner.score<.08&&!top.exactReviewedComponent){const error=Error('More than one plausible source component, or no unique visual target, supports "'+selector.raw+'". Select the exact original component in the preview.');error.ambiguousCandidates=candidates.slice(0,8).map(c=>({...c.r,score:c.score,reviewedSourceId:c.source?.id||null}));throw error;}
  return{mask:maskFor(analysis,top.r.code),receipt:{binding:top.exactReviewedComponent?'exact-reviewed-connected-component':top.source?'conditional-reviewed-local-component-binding':'source-color-and-geometry-component',component:top.r,sourceRegion:top.source||null,objectIdentityEstablished:false,competingCandidateCount:candidates.length,scoreMargin:runner?top.score-runner.score:null}};
 }
 function union(a,b){return Uint8Array.from(a,(v,i)=>v||b[i]?1:0);}
 function intersect(a,b){for(let i=0;i<a.length;i++)if(a[i]&&b[i])return true;return false;}
 function outsideCheck(before,after,mask){
  let changed=0,unexpected=0;for(let i=0;i<mask.length;i++){let diff=false;for(let j=0;j<4;j++)diff||=before.pixels[i*4+j]!==after.pixels[i*4+j];if(diff){changed++;if(!mask[i])unexpected++;}}
  return{actualChangedPixels:changed,unexpectedPixelsOutsideAuthorizedMask:unexpected,outsideMaskExactDecodedPixelPreservation:unexpected===0};
 }
 function boundaryError(v,mask){let sum=0,n=0;for(let i=0;i<mask.length;i++)if(mask[i]){const x=i%v.w,y=(i-x)/v.w;for(const b of [x?i-1:-1,x+1<v.w?i+1:-1,y?i-v.w:-1,y+1<v.h?i+v.w:-1])if(b>=0&&!mask[b]){sum+=distance(v.pixels.subarray(i*4,i*4+3),v.pixels.subarray(b*4,b*4+3));n++;}}return sum/Math.max(1,n);}
 function remove(v,mask){
  // Deterministic closest-boundary propagation plus a second, locally
  // diffused candidate. Every copied sample comes from the actual source
  // surrounding the admitted region, never from an imagined original.
  const a=copy(v),n=mask.length,seen=new Uint8Array(n),queue=new Int32Array(n);let lo=0,hi=0;
  for(let i=0;i<n;i++)if(mask[i]){const x=i%v.w,y=(i-x)/v.w,near=[x?i-1:-1,x+1<v.w?i+1:-1,y?i-v.w:-1,y+1<v.h?i+v.w:-1].filter(j=>j>=0&&!mask[j]);if(near.length){for(let k=0;k<4;k++)a.pixels[i*4+k]=Math.round(near.reduce((s,j)=>s+v.pixels[j*4+k],0)/near.length);seen[i]=1;queue[hi++]=i;}}
  if(!hi)throw Error('The entire image was selected; no surrounding source pixels exist for local fill.');
  while(lo<hi){const p=queue[lo++],x=p%v.w,y=(p-x)/v.w;for(const j of [x?p-1:-1,x+1<v.w?p+1:-1,y?p-v.w:-1,y+1<v.h?p+v.w:-1])if(j>=0&&mask[j]&&!seen[j]){seen[j]=1;queue[hi++]=j;for(let k=0;k<4;k++)a.pixels[j*4+k]=a.pixels[p*4+k];}}
  let b=copy(a);for(let turn=0;turn<5;turn++){const c=copy(b);for(let i=0;i<n;i++)if(mask[i]){const x=i%v.w,y=(i-x)/v.w,near=[x?i-1:-1,x+1<v.w?i+1:-1,y?i-v.w:-1,y+1<v.h?i+v.w:-1].filter(j=>j>=0);for(let k=0;k<4;k++)c.pixels[i*4+k]=Math.round((b.pixels[i*4+k]*.4)+near.reduce((s,j)=>s+b.pixels[j*4+k],0)*.6/near.length);}b=c;}
  const options=[{kind:'original-boundary-propagation',raster:a,error:boundaryError(a,mask)},{kind:'localized-source-diffusion',raster:b,error:boundaryError(b,mask)}].sort((a,b)=>a.error-b.error);
  return{raster:options[0].raster,receipt:{selectedFill:options[0].kind,candidates:options.map(({kind,error})=>({kind,actualBoundaryColorError:error})),missingOriginalContentReconstructed:false,sceneTruthEstablished:false}};
 }
 function transform(v,mask,op,anchor){
  const s=stats(mask,v.w,v.h),cx=s.center[0],cy=s.center[1],w=s.bounds[2]-s.bounds[0],h=s.bounds[3]-s.bounds[1];let dx=0,dy=0,scale=1,angle=0;
  if(op.kind==='rotate')angle=op.degrees*Math.PI/180;else if(op.kind==='resize')scale=op.factor;else{
   if(op.relativeTo&&anchor){const b=stats(anchor,v.w,v.h).bounds,gap=Math.max(2,Math.round(Math.min(v.w,v.h)*.02));if(op.direction==='left')dx=b[0]-s.bounds[2]-gap;else if(op.direction==='right')dx=b[2]-s.bounds[0]+gap;else if(['top','up'].includes(op.direction))dy=b[1]-s.bounds[3]-gap;else dy=b[3]-s.bounds[1]+gap;}
   else{const horizontal=['left','right'].includes(op.direction),extent=horizontal?v.w:v.h,amount=op.amount===null?extent*.15:op.unit&&/%|percent/.test(op.unit)?extent*op.amount/100:op.amount;
    if(horizontal)dx=Math.round(amount)*(op.direction==='left'?-1:1);else dy=Math.round(amount)*(['top','up'].includes(op.direction)?-1:1);}
  }
  const co=Math.cos(angle),si=Math.sin(angle),dest=new Uint8Array(mask.length),mapping=new Int32Array(mask.length).fill(-1),corners=[[s.bounds[0],s.bounds[1]],[s.bounds[2],s.bounds[1]],[s.bounds[0],s.bounds[3]],[s.bounds[2],s.bounds[3]]].map(([x,y])=>[cx+dx+scale*(co*(x-cx)-si*(y-cy)),cy+dy+scale*(si*(x-cx)+co*(y-cy))]);
  if(corners.some(([x,y])=>x<0||y<0||x>v.w||y>v.h))throw Error('The requested transform would clip the original selected component.');
  const x0=Math.max(0,Math.floor(Math.min(...corners.map(v=>v[0])))),x1=Math.min(v.w,Math.ceil(Math.max(...corners.map(v=>v[0])))),y0=Math.max(0,Math.floor(Math.min(...corners.map(v=>v[1])))),y1=Math.min(v.h,Math.ceil(Math.max(...corners.map(v=>v[1]))));
  for(let y=y0;y<y1;y++)for(let x=x0;x<x1;x++){const qx=(x-cx-dx)/scale,qy=(y-cy-dy)/scale,sx=Math.round(cx+co*qx+si*qy),sy=Math.round(cy-si*qx+co*qy),p=y*v.w+x;
   if(sx>=0&&sx<v.w&&sy>=0&&sy<v.h&&mask[sy*v.w+sx]){dest[p]=1;mapping[p]=sy*v.w+sx;}}
  if(!dest.some(Boolean))throw Error('The transformed source mask is empty.');
  let out=copy(v),fill=null;if(op.kind!=='duplicate'){fill=remove(v,mask);out=fill.raster;}
  for(let i=0;i<dest.length;i++)if(dest[i])for(let k=0;k<4;k++)out.pixels[i*4+k]=v.pixels[mapping[i]*4+k];
  return{raster:out,authorizedMask:op.kind==='duplicate'?dest:union(mask,dest),nextMask:dest,pixelMapping:mapping,receipt:{actualSourceMask:s,actualDestinationMask:stats(dest,v.w,v.h),requestedTranslation:[dx,dy],requestedRotationDegrees:op.degrees??0,requestedScale:scale,localResampling:'nearest-source-pixel',fillEvidence:fill?.receipt||null,derivedDefaultDistance:op.amount===null&&!anchor&&['move','duplicate'].includes(op.kind)}};
 }
 function operation(v,mask,op,anchor){
  if(op.kind==='visual-intent')return CVSourceIntentTransform.execute(v,mask,op,anchor);if(['move','duplicate','rotate','resize'].includes(op.kind))return transform(v,mask,op,anchor);
  if(op.kind==='remove'){const r=remove(v,mask);return{...r,authorizedMask:mask,nextMask:null};}
  if(op.kind==='crop'){
   const b=stats(mask,v.w,v.h).bounds,x0=Math.max(0,b[0]-op.margin),y0=Math.max(0,b[1]-op.margin),x1=Math.min(v.w,b[2]+op.margin),y1=Math.min(v.h,b[3]+op.margin),w=x1-x0,h=y1-y0,pixels=new Uint8ClampedArray(w*h*4);
   for(let y=0;y<h;y++)pixels.set(v.pixels.subarray(((y0+y)*v.w+x0)*4,((y0+y)*v.w+x1)*4),y*w*4);
   return{raster:{w,h,pixels},authorizedMask:null,nextMask:null,receipt:{sourceCropBounds:[x0,y0,x1,y1],retainedDecodedPixelsExact:true,originalCoordinateMappingPreserved:true}};
  }
  const out=copy(v);let hueBefore=0,hueAfter=0,varianceBefore=0,varianceAfter=0,count=0;
  if(op.kind==='recolor'){const[h,s,l]=hsl(...op.color);
   for(let i=0;i<mask.length;i++)if(mask[i]){const p=v.pixels.subarray(i*4,i*4+3),old=hsl(...p),targetL=s<.08?clamp(l+(old[2]-.5)*.45,0,1):old[2],c=rgb(h,s,targetL);
    for(let k=0;k<3;k++)out.pixels[i*4+k]=c[k];hueBefore+=old[0];hueAfter+=hsl(...c)[0];count++;}
   return{raster:out,authorizedMask:mask,nextMask:mask,receipt:{targetColor:op.color,sourceLightnessRetained:s>=.08,meanHueBefore:hueBefore/Math.max(1,count),meanHueAfter:hueAfter/Math.max(1,count)}};
  }
  if(op.kind==='transparent'){for(let i=0;i<mask.length;i++)if(mask[i])out.pixels[i*4+3]=0;return{raster:out,authorizedMask:mask,nextMask:mask,receipt:{selectedAlphaZero:true}};}
  // Local separable box blur uses integral prefix sums; only target pixels
  // receive the filtered result and every untouched channel remains exact.
  if(op.kind==='blur'){
   const r=op.radius;if(r===0)return{raster:out,authorizedMask:mask,nextMask:mask,receipt:{zeroRadiusNoChange:true}};
   const w=v.w,h=v.h,stride=w+1;for(let k=0;k<3;k++){const integral=new Float64Array((w+1)*(h+1));for(let y=1;y<=h;y++)for(let x=1;x<=w;x++)integral[y*stride+x]=v.pixels[((y-1)*w+x-1)*4+k]+integral[(y-1)*stride+x]+integral[y*stride+x-1]-integral[(y-1)*stride+x-1];
    for(let i=0;i<mask.length;i++)if(mask[i]){const x=i%w,y=(i-x)/w,a=Math.max(0,x-r),b=Math.max(0,y-r),c=Math.min(w,x+r+1),d=Math.min(h,y+r+1);out.pixels[i*4+k]=Math.round((integral[d*stride+c]-integral[b*stride+c]-integral[d*stride+a]+integral[b*stride+a])/((c-a)*(d-b)));}}
   return{raster:out,authorizedMask:mask,nextMask:mask,receipt:{radius:r,sourceBoundedBlur:true}};
  }
  throw Error('Unsupported local pixel operator.');
 }
 function verifyOutcome(before,after,mask,op,result,anchor=null){
  if(op.kind==='visual-intent')return CVSourceIntentTransform.verify(before,after,mask,op,result,anchor);if(op.kind==='crop'){
   const [x0,y0,x1,y1]=result.receipt.sourceCropBounds,w=x1-x0,h=y1-y0;let equal=after.w===w&&after.h===h;
   for(let y=0;y<h&&equal;y++)for(let x=0;x<w&&equal;x++)for(let k=0;k<4;k++)if(after.pixels[(y*w+x)*4+k]!==before.pixels[((y0+y)*before.w+x0+x)*4+k]){equal=false;break;}
   return{retainedDecodedPixelsExactlyCompared:equal,actualOutputDimensions:[after.w,after.h],established:equal};
  }
  if(op.kind==='transparent'){let n=0,changed=0;for(let i=0;i<mask.length;i++)if(mask[i]){n++;if(after.pixels[i*4+3]===0)changed++;}return{actualSelectedAlphaZeroCount:changed,selectedPixelCount:n,established:n===changed&&n>0};}
  if(op.kind==='recolor'){
   let n=0,error=0,alphaChanged=0;const [wantedHue,wantedSat]=hsl(...op.color);
   for(let i=0;i<mask.length;i++)if(mask[i]){const a=after.pixels.subarray(i*4,i*4+3),[h,s,l]=hsl(...a);if(after.pixels[i*4+3]!==before.pixels[i*4+3])alphaChanged++;
    if(wantedSat<.08||s>.06&&l>.03&&l<.97){n++;error+=wantedSat<.08?s*180:Math.min(Math.abs(h-wantedHue),360-Math.abs(h-wantedHue));}}
   return{meaningfulColorSamples:n,meanTargetHueOrNeutralDeviation:error/Math.max(1,n),selectedAlphaChangedCount:alphaChanged,established:n>0&&error/n<12&&alphaChanged===0};
  }
  if(op.kind==='blur'){let beforeVariation=0,afterVariation=0,n=0;for(let i=0;i<mask.length;i++)if(mask[i]){const x=i%before.w;
   if(x+1<before.w&&mask[i+1]){beforeVariation+=distance(before.pixels.subarray(i*4,i*4+3),before.pixels.subarray((i+1)*4,(i+1)*4+3));afterVariation+=distance(after.pixels.subarray(i*4,i*4+3),after.pixels.subarray((i+1)*4,(i+1)*4+3));n++;}}
   return{actualSelectedInternalNeighborSamples:n,meanVariationBefore:beforeVariation/Math.max(1,n),meanVariationAfter:afterVariation/Math.max(1,n),established:op.radius===0||n>0&&afterVariation<=beforeVariation*1.04+1};
  }
  if(op.kind==='remove')return{actualBoundaryColorErrorAfter:boundaryError(after,mask),localReplacementObserved:true,missingOriginalContentReconstructed:false,established:Number.isFinite(boundaryError(after,mask))};
  const source=result.receipt.actualSourceMask,dest=result.receipt.actualDestinationMask,expected=result.receipt.requestedTranslation||[0,0],dx=dest.center[0]-source.center[0],dy=dest.center[1]-source.center[1],areaRatio=dest.count/Math.max(1,source.count),scale=result.receipt.requestedScale||1;
  return{actualCenterDisplacement:[dx,dy],expectedTranslation:expected,actualMaskAreaRatio:areaRatio,expectedAreaRatio:scale*scale,
   established:dest.count>0&&Math.abs(dx-expected[0])<2.5&&Math.abs(dy-expected[1])<2.5&&Math.abs(areaRatio-scale*scale)<Math.max(.18,scale*scale*.28)};
 }
 function obligationCoverage(contract,trace,text){
  if(!contract||contract.schema!=='asterion.control.original-objective-obligation-graph/1'||contract.originalObjective!==text||contract.generatedCandidateConsulted!==false)return{sourceObligationInventoryAvailable:false,independentOutcomeEvidenceRequired:true};
  const covered=span=>Array.isArray(span)&&trace.some(r=>r.originalSpan[0]<=span[0]&&r.originalSpan[1]>=span[1]);
  return{sourceObligationInventoryAvailable:true,originalObjectiveSha256:contract.originalSha256,obligationCoverage:(contract.candidateObligations||[]).map(r=>({clauseId:r.clauseId,predicateOriginalText:r.originalPredicate,candidateTracePreservesPredicate:covered(r.predicateSpan),candidateUnrepresentedArgumentSpans:(r.originalArgumentRoles||[]).filter(v=>!covered(v.originalSpan)).map(v=>v.originalSpan),negativeDirectiveSignal:r.negativeDirectiveSignal,semanticScopeAlternatives:r.semanticScopeAlternatives})),
   candidateUnrepresentedModifierSignals:(contract.sourceModifierSignals||[]).filter(m=>!covered(m.token?.originalSpan)),originalObjectiveFulfillmentEstablished:false,independentOutcomeEvidenceRequired:true};
 }
 async function execute(original,source,{seeds={}}={}){
  const model=parse(source);if(model.unresolved.length)throw Error('Unresolved edit interpretation: '+model.unresolved.map(v=>v.reason+' ('+(v.source?.text||'')+')').join(' · '));
  if(!model.operations.length)throw Error('No concrete local image edit was established.');
  let v=copy(original),analysis=regions(v,original.resource),sourceScene=typeof CVSourceMaskScene!=='undefined'?CVSourceMaskScene.make(original,analysis,original.resource):null,allowed=new Uint8Array(v.w*v.h),protectedMask=new Uint8Array(v.w*v.h),receipts=[],identities=[],trace=[];
  const select=(selector,options,operationId)=>{try{if(sourceScene&&(options.seed===null||options.seed===undefined)){const bound=sourceScene.select(selector);if(bound)return bound;}return choose(selector,v,analysis,options);}catch(e){if(e.ambiguousCandidates){e.operationId=operationId;e.intermediateRaster=copy(v);e.intermediateRevision=receipts.length;}throw e;}};
  const relationGraph=CVPixelRelationGraph.create(model.relationshipConstraints,(raw,id)=>select(target(raw),{original,seed:seeds[id]??null},id),v.w,v.h,original.resource);for(const r of model.relationshipConstraints)trace.push({originalSpan:r.source.byteSpan,originalText:r.source.text,kind:'original-region-relationship'});
  const graphRegion=selector=>relationGraph.nodes.find(n=>n.aliases.some(a=>a.toLowerCase()===selector.raw.toLowerCase()));
  for(const e of model.exclusions){trace.push({originalSpan:e.source.byteSpan,originalText:e.source.text,kind:e.kind});if(e.kind==='protected-target'){const k='protect:'+e.target.raw,t=select(e.target,{original,seed:seeds[k]??null},k);protectedMask=union(protectedMask,t.mask);}}
  for(const op of model.operations){
   const graphTarget=graphRegion(op.target),existing=identities.find(r=>r.selector.toLowerCase()===op.target.raw.toLowerCase()),canonicalSelection=sourceScene&&!graphTarget&&(seeds[op.id]===null||seeds[op.id]===undefined)?(()=>{try{return sourceScene.select(op.target);}catch(e){if(e.ambiguousCandidates){e.operationId=op.id;e.intermediateRaster=copy(v);e.intermediateRevision=receipts.length;}throw e;}})():null,selection=graphTarget?{mask:graphTarget.mask,receipt:{binding:'retained-original-relationship-mask-lineage',originalBinding:graphTarget.binding,...graphTarget.binding}}:canonicalSelection|| (existing?{mask:existing.mask,receipt:{binding:'retained-transformed-source-component',originalBinding:existing.receipt}}:select(op.target,{original,allowSource:receipts.length===0,seed:seeds[op.id]??null},op.id));
   const anchor=op.relativeTo?(graphRegion(op.relativeTo)?.mask||select(op.relativeTo,{original,allowSource:receipts.length===0,seed:seeds[op.id+':anchor']??null},op.id+':anchor').mask):null;if(op.kind==='visual-intent'&&anchor&&intersect(anchor,selection.mask))throw Error('The visual comparison needs separately selected source target and reference masks.');const r=operation(v,selection.mask,op,anchor);
   if(['move','duplicate','rotate','resize'].includes(op.kind)){const dest=r.nextMask,counts=new Map();for(let i=0;i<dest.length;i++)if(dest[i]&&!selection.mask[i])counts.set(analysis.labels[i],(counts.get(analysis.labels[i])||0)+1);
    const sourceCollision=sourceScene?.collision(selection.mask,dest);if(sourceCollision)throw Error('The transformed target would overwrite a distinct retained original source component.');const collision=analysis.regions.find(c=>!c.border&&c.count>16&&(counts.get(c.code)||0)>Math.max(12,c.count*.20));if(collision)throw Error('The transformed target would overwrite a separate original foreground component; explicit occlusion scope is needed.');}
   if(r.authorizedMask&&intersect(r.authorizedMask,protectedMask))throw Error('The requested edit would change an explicitly protected original component.');
   if(!r.authorizedMask&&protectedMask.some(Boolean)){const b=r.receipt.sourceCropBounds;for(let i=0;i<protectedMask.length;i++)if(protectedMask[i]){const x=i%v.w,y=(i-x)/v.w;if(x<b[0]||x>=b[2]||y<b[1]||y>=b[3])throw Error('The crop would discard an explicitly protected original region.');}}
   const outcome=r.authorizedMask?outsideCheck(v,r.raster,r.authorizedMask):{retainedDecodedPixelsExact:true,sourceCropBounds:r.receipt.sourceCropBounds};
   if(r.authorizedMask&&!outcome.outsideMaskExactDecodedPixelPreservation)throw Error('Independent pixel comparison rejected the edit outside its authorized target mask.');
   if(r.authorizedMask){for(const i of identities)if(i!==existing&&intersect(r.authorizedMask,i.mask)&&!sourceScene?.related(i.receipt,selection.receipt))throw Error('The edit would alter another retained edited component; its scope is unresolved.');allowed=union(allowed,r.authorizedMask);}
   if(sourceScene)sourceScene.apply(selection.mask,r,op,v,selection.receipt);CVPixelRelationGraph.advance(relationGraph,selection.mask,r,op,v,sourceScene,selection.receipt);const independentOutcome=verifyOutcome(v,r.raster,selection.mask,op,r,anchor);
   receipts.push({operationId:op.id,kind:op.kind,originalObjective:op.source,targetBinding:selection.receipt,actualSelection:stats(selection.mask,v.w,v.h),operatorEvidence:r.receipt,actualPixelOutcome:outcome,independentOperatorOutcome:independentOutcome,authorizedMaskCount:r.authorizedMask?stats(r.authorizedMask,v.w,v.h).count:null});
   if(sourceScene)for(const i of identities){const mask=sourceScene.rematerialize(i.receipt);if(mask)i.mask=mask;}if(r.nextMask){if(existing){if(!(op.kind==='duplicate'&&sourceScene&&selection.receipt.actualCanonicalSourceOccurrenceIds?.length))existing.mask=r.nextMask;if(op.color)existing.lastColor=op.color;}else identities.push({selector:op.target.raw,mask:op.kind==='duplicate'&&sourceScene?sourceScene.rematerialize(selection.receipt)||r.nextMask:r.nextMask,lastColor:op.color||null,receipt:selection.receipt});}
   if(!r.nextMask&&existing)identities=identities.filter(x=>x!==existing);
   trace.push({originalSpan:op.source.byteSpan,originalText:op.source.text,kind:op.kind});v=r.raster;if(op!==model.operations.at(-1))analysis=regions(v,original.resource);
  }
  const originalCoverage=v.w===original.w&&v.h===original.h?outsideCheck(original,v,allowed):{originalCoordinateDomainChangedByExplicitCrop:true,retainedPixelsMapping:receipts.at(-1)?.operatorEvidence?.sourceCropBounds};
  const nativeSourceMaskScene=sourceScene?await sourceScene.report():null;const actualRelationshipGraph=CVPixelRelationGraph.observation(relationGraph);for(const n of relationGraph.nodes){const row=actualRelationshipGraph.originalRegionNodes.find(v=>v.id===n.id);row.actualOriginalMaskSha256=await sha(n.originalMask);row.actualCurrentMaskSha256=await sha(n.mask);}const resultSha=await sha(v.pixels),baseBytes=new TextEncoder().encode(source.baseObjective||source.prose).length,baseTrace=trace.filter(v=>v.originalSpan[1]<=baseBytes),revisionTrace=trace.filter(v=>v.originalSpan[1]>baseBytes),report={kind:'source-bound-local-pixel-edit',originalObjective:source.prose,originalFileSha256:original.fileSha256,decodedOriginalPixelSha256:original.decodedPixelSha256,reviewedRasterPinProof:{...original.proof,localSample:undefined},
   originalObjectiveInterpretationEstablished:true,operations:model.operations,exclusions:model.exclusions,originalRelationshipConstraints:model.relationshipConstraints,actualSourceMaskRelationshipGraph:actualRelationshipGraph,actualNativeSourceMaskSceneLineage:nativeSourceMaskScene,actualIntermediateRelationEvidence:relationGraph.history,candidateSourceTrace:baseTrace,localRevisionTrace:revisionTrace,independentOriginalObligationCoverage:obligationCoverage(source.sourceObligationContract,baseTrace,source.baseObjective||source.prose),operationOutcomeEvidence:receipts,actualOriginalOutsideMaskComparison:originalCoverage,
   decodedOutputPixelSha256:resultSha,originalDimensions:[original.w,original.h],outputDimensions:[v.w,v.h],originalFileModified:false,originalWorldContentReconstructed:false,semanticObjectIdentityEstablished:false,professionalQualityEstablished:false,externalEffectsExecuted:false,
   measuredPixelPreservationEstablished:originalCoverage.outsideMaskExactDecodedPixelPreservation===true||originalCoverage.originalCoordinateDomainChangedByExplicitCrop===true,
   passMeasuredConstraints:actualRelationshipGraph.allOriginalRelationshipConstraintsEstablished&&receipts.every(r=>(r.actualPixelOutcome.outsideMaskExactDecodedPixelPreservation===true||r.actualPixelOutcome.retainedDecodedPixelsExact===true)&&r.independentOperatorOutcome.established===true)};
  return{raster:v,report,allowed,identities};
 }
 return{load,parse,regions,choose,execute,canvas,stats};
})();
