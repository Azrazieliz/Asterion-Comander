// Source-induced reusable visual operators. Original silhouette observations
// become signed-distance fields; novel contours are synthesized by recombining
// fields and independently checking geometry, style continuity and departure
// from every retained source. No named object templates or external models.
const CVLearnedGeometry=(()=>{
 const N=64,S=N*N,clamp=(v,a,b)=>Math.max(a,Math.min(b,v)),pin=s=>typeof s==='string'&&/^[a-f0-9]{64}$/.test(s);
 function pack(mask){let out='';for(let i=0;i<mask.length;i+=4){let v=0;for(let j=0;j<4;j++)v=v*2+(mask[i+j]?1:0);out+=v.toString(16);}return out;}
 function unpack(hex){if(typeof hex!=='string'||hex.length!==S/4||!/^[a-f0-9]+$/i.test(hex))throw Error('Invalid bounded original silhouette observation.');const mask=new Uint8Array(S);for(let i=0;i<hex.length;i++){const v=parseInt(hex[i],16);for(let j=0;j<4;j++)mask[i*4+j]=(v>>(3-j))&1;}return mask;}
 function components(mask){
  const marks=new Uint8Array(S),holes=[];let filled=0,count=0,area=0,minX=N,minY=N,maxX=-1,maxY=-1,reflection=0,union=0,perimeter=0;
  for(let i=0;i<S;i++){const x=i%N,y=(i-x)/N,j=y*N+N-1-x;reflection+=mask[i]!==mask[j];union+=mask[i]||mask[j];if(mask[i]){area++;minX=Math.min(minX,x);maxX=Math.max(maxX,x);minY=Math.min(minY,y);maxY=Math.max(maxY,y);
    perimeter+=!x||!mask[i-1]?1:0;perimeter+=x===N-1||!mask[i+1]?1:0;perimeter+=!y||!mask[i-N]?1:0;perimeter+=y===N-1||!mask[i+N]?1:0;}
   if(marks[i])continue;const q=[i],v=mask[i];marks[i]=1;let border=false;
   for(let j=0;j<q.length;j++){const a=q[j],x=a%N,y=(a-x)/N;border||=x===0||x===N-1||y===0||y===N-1;for(const b of [x?a-1:-1,x+1<N?a+1:-1,y?a-N:-1,y+1<N?a+N:-1])if(b>=0&&!marks[b]&&mask[b]===v){marks[b]=1;q.push(b);}}
   if(v){filled++;count=Math.max(count,q.length);}else if(!border)holes.push(q);
  }
  const w=Math.max(1,maxX-minX+1),h=Math.max(1,maxY-minY+1);
  return{foregroundComponents:filled,enclosedHoles:holes.length,areaFraction:area/S,fillFraction:area/(w*h),aspect:w/h,reflectionMismatch:reflection/Math.max(1,union),boundaryComplexity:perimeter/Math.sqrt(Math.max(1,area)),largestComponentFraction:count/Math.max(1,area),bounds:[minX,minY,maxX+1,maxY+1],holeComponents:holes};
 }
 const descriptors=mask=>{const{holeComponents,...rest}=components(mask);return rest;};
 function chamfer(mask,target){
  const d=Float32Array.from(mask,v=>v===target?0:1e6),diag=Math.SQRT2;
  for(let y=0;y<N;y++)for(let x=0;x<N;x++){const i=y*N+x;d[i]=Math.min(d[i],x?d[i-1]+1:1e6,y?d[i-N]+1:1e6,x&&y?d[i-N-1]+diag:1e6,x+1<N&&y?d[i-N+1]+diag:1e6);}
  for(let y=N-1;y>=0;y--)for(let x=N-1;x>=0;x--){const i=y*N+x;d[i]=Math.min(d[i],x+1<N?d[i+1]+1:1e6,y+1<N?d[i+N]+1:1e6,x+1<N&&y+1<N?d[i+N+1]+diag:1e6,x&&y+1<N?d[i+N-1]+diag:1e6);}
  return d;
 }
 function signed(mask){const inner=chamfer(mask,0),outer=chamfer(mask,1);return Float32Array.from(mask,(v,i)=>v?-inner[i]:outer[i]);}
 function sample(f,x,y){if(x<0||y<0||x>=N-1||y>=N-1)return 12;const a=Math.floor(x),b=Math.floor(y),u=x-a,v=y-b,i=b*N+a;return f[i]*(1-u)*(1-v)+f[i+1]*u*(1-v)+f[i+N]*(1-u)*v+f[i+N+1]*u*v;}
 function iou(a,b){let same=0,all=0;for(let i=0;i<S;i++){same+=a[i]&&b[i];all+=a[i]||b[i];}return same/(all||1);}
 function signature(g){
  const c=document.createElement('canvas');c.width=c.height=N;const ctx=c.getContext('2d',{willReadFrequently:true}),[x,y,w,h]=g.bounds,f=(N-10)/Math.max(w,h);
  ctx.setTransform(f,0,0,f,5+(N-10-w*f)/2-x*f,5+(N-10-h*f)/2-y*f);ctx.fill(g.path,'evenodd');
  const bytes=ctx.getImageData(0,0,N,N).data;return Uint8Array.from({length:S},(_,i)=>bytes[4*i+3]>100?1:0);
 }
 function hue(hex){const a=[1,3,5].map(i=>parseInt(hex.slice(i,i+2),16)/255),max=Math.max(...a),min=Math.min(...a),d=max-min;if(!d)return 0;let h=max===a[0]?((a[1]-a[2])/d)%6:max===a[1]?(a[2]-a[0])/d+2:(a[0]-a[1])/d+4;return(h*60+360)%360;}
 function stable(v){return JSON.stringify(v);}
 async function digest(v){return[...new Uint8Array(await crypto.subtle.digest('SHA-256',new TextEncoder().encode(stable(v))))].map(x=>x.toString(16).padStart(2,'0')).join('');}
 async function learn(assets){
  if(!Array.isArray(assets)||assets.length<2||assets.length>6)throw Error('Select two to six separable original visual reference forms.');
  const samples=[],seen=new Set();
  for(const a of assets){
   if(!pin(a.originalPngSha256)||seen.has(a.originalPngSha256))throw Error('Each distinct selected original reference needs its exact source digest.');
   seen.add(a.originalPngSha256);const g=await CVVocabulary.acquire(a,{separatePaper:true}),mask=signature(g),features=descriptors(mask);
   if(features.areaFraction<.025||features.areaFraction>.84||features.largestComponentFraction<.4)throw Error('A selected source contour cannot establish a usable visual operator basis.');
   samples.push({sourceName:a.name,originalPngSha256:a.originalPngSha256,originalSize:a.originalSize,sourceContourDigest:await digest(g.shape),maskHex:pack(mask),measuredFeatures:features,pigments:g.palette});
  }
  const model={schema:'asterion.control.source-induced-contour-operators/1',grid:N,samples,sourcePixelFilesIncluded:false,objectIdentityEstablished:false,sourceFilesObservedDuringLearning:true,
   operators:['signed-distance-morph','field-union','field-intersection','field-offset-composition','bounded-warp','subtractive-aperture'],styleIdentity:'source-specific silhouette and pigment basis'};
  model.digest=await digest(model);return model;
 }
 async function reopen(v){
  if(v?.schema!=='asterion.control.source-induced-contour-operators/1'||v.grid!==N||v.sourcePixelFilesIncluded!==false||v.objectIdentityEstablished!==false||!pin(v.digest)||!Array.isArray(v.samples)||v.samples.length<2||v.samples.length>6)throw Error('Invalid data-only learned contour operator model.');
  const copy={...v};delete copy.digest;if(await digest(copy)!==v.digest)throw Error('The saved learned contour model digest differs.');
  const seen=new Set();for(const a of v.samples){if(typeof a.sourceName!=='string'||!a.sourceName.trim()||a.sourceName.length>96||!pin(a.originalPngSha256)||seen.has(a.originalPngSha256)||!pin(a.sourceContourDigest)||!Array.isArray(a.pigments)||!a.pigments.length||a.pigments.length>6||a.pigments.some(c=>!/^#[0-9a-f]{6}$/i.test(c)))throw Error('Invalid retained visual source witness.');seen.add(a.originalPngSha256);
   if(stable(descriptors(unpack(a.maskHex)))!==stable(a.measuredFeatures))throw Error('Retained contour features do not follow from the saved source silhouette.');}
  return v;
 }
 function styleDistance(a,b){return .6*Math.abs(Math.log(a.aspect/b.aspect))+.8*Math.abs(a.fillFraction-b.fillFraction)+.35*Math.abs(a.reflectionMismatch-b.reflectionMismatch)+.16*Math.abs(a.boundaryComplexity-b.boundaryComplexity)+.08*Math.abs(a.enclosedHoles-b.enclosedHoles);}
 function fillHoles(mask){const q=components(mask).holeComponents;for(const h of q)for(const i of h)mask[i]=1;}
 function apertures(mask,meaning,profile){
  const n=meaning.apertureCount;if(!n)return[];
  const groups=meaning.apertureGroups?.length?meaning.apertureGroups:[{geometry:'radial',count:n,sourceGroup:null}];
  if(typeof CVConceptual==='undefined')return null;
  const planned=CVConceptual.apertureContours(mask,N,N,groups,meaning.explicitSymmetry,.92+(profile.dilate||0)*.05);
  if(!planned)return null;
  for(const hole of planned){const xs=hole.points.map(p=>p[0]),ys=hole.points.map(p=>p[1]);for(let y=Math.max(0,Math.floor(Math.min(...ys)));y<Math.min(N,Math.ceil(Math.max(...ys)));y++)for(let x=Math.max(0,Math.floor(Math.min(...xs)));x<Math.min(N,Math.ceil(Math.max(...xs)));x++)if(CVConceptual.pointIn(x+.5,y+.5,hole.points))mask[y*N+x]=0;}
  return planned;
 }
 function synthMask(a,b,profile,meaning){
  const mask=new Uint8Array(S),c=Math.cos(profile.angle),s=Math.sin(profile.angle),sx=Math.sqrt(clamp(meaning.aspect,.6,1.7)),sy=1/sx;
  for(let y=1;y<N-1;y++)for(let x=1;x<N-1;x++){
   const ux=(x-N/2)/sx,uy=(y-N/2)/sy,px=c*ux+s*uy+N/2,py=-s*ux+c*uy+N/2;
   let va=sample(a,px+profile.shift,py+profile.warp*Math.sin(ux/8)),vb=sample(b,px-profile.shift,py-profile.warp*Math.cos(uy/9));
   let v=profile.operator==='field-union'?Math.min(va,vb):profile.operator==='field-intersection'?Math.max(va,vb):va*(1-profile.mix)+vb*profile.mix;
   if(meaning.explicitSymmetry){const qx=N-1-px;const u=sample(a,qx,py)*(1-profile.mix)+sample(b,qx,py)*profile.mix;v=(v+u)/2;}
   if(v<profile.dilate)mask[y*N+x]=1;
  }
  if(meaning.hollow||meaning.explicitSolid){fillHoles(mask);if(meaning.hollow)mask.aperturePrograms=apertures(mask,meaning,profile);else mask.aperturePrograms=[];}
  return mask;
 }
 function preferenceFor(profile,preferences){
  if(!preferences?.orders)return{penalty:0,applied:[]};
  const applied=[],values=profile.features||[];
  for(const r of preferences.orders){if(!r.preferredFeature||!r.otherFeature)continue;
   if(values.includes(r.otherFeature)&&!values.includes(r.preferredFeature))applied.push({ownerSources:r.ownerSources,preferred:r.preferredFeature,disfavored:r.otherFeature,qualification:r.qualification});
  }return{penalty:applied.length*.08,applied};
 }
 function synthesize(node,global,vocabulary,authorEvidence,explicitHue=null){
  const m=node.meaning,rows=vocabulary.samples.map(a=>({...a,mask:unpack(a.maskHex)})),fields=rows.map(a=>signed(a.mask)),terms=new Set(node.label.toLowerCase().split(/\W+/).filter(Boolean));
  const exact=rows.map((a,i)=>({i,score:a.sourceName.toLowerCase().split(/\W+/).filter(v=>terms.has(v)).length})).sort((a,b)=>b.score-a.score);
  const target=exact[0]?.score>0&&exact[0].score!==exact[1]?.score?exact[0].i:null,attempts=[];let best=null;
  for(let i=0;i<18;i++){
   const ai=target!==null?target:i%rows.length,bi=(ai+1+Math.floor(i/rows.length)%Math.max(1,rows.length-1))%rows.length,
    operator=['signed-distance-morph','field-union','field-intersection'][Math.floor(i/3)%3],mix=.28+(i%3)*.22,
    profile={ai,bi,operator,mix,shift:(i%4-1.5)*2.1,warp:1.5+(i%3)*1.3,angle:(i%5-2)*.07,dilate:(i%3-1)*.65};
   const mask=synthMask(fields[ai],fields[bi],profile,m),measured=descriptors(mask),apertureTopology=typeof CVConceptual==='undefined'?null:CVConceptual.observedTopology(mask,N,N,mask.aperturePrograms||[]),similarities=rows.map(r=>iou(r.mask,mask)),nearest=Math.max(...similarities),style=Math.min(...rows.map(r=>styleDistance(r.measuredFeatures,measured))),
    hard=measured.foregroundComponents===1&&(m.geometry!=='faceted'||measured.boundaryComplexity>5.2)&&measured.areaFraction>.04&&measured.areaFraction<.82&&(!m.hollow||measured.enclosedHoles===m.apertureCount&&!!mask.aperturePrograms&&apertureTopology?.allObservedHolesAccountedByDistinctConstructedContours===true)&&(!m.explicitSolid||measured.enclosedHoles===0)&&(!m.explicitSymmetry||measured.reflectionMismatch<.16),
    novel=nearest<.95&&nearest>.19,featureTags=[operator.replace(/-/g,' ')],
    preference=preferenceFor({features:featureTags},authorEvidence),loss=style+.65*Math.abs(nearest-.70)+preference.penalty;
   const receipt={profile,sourceBasis:[rows[ai].originalPngSha256,rows[bi].originalPngSha256],measured,sourceSilhouetteIoU:similarities,nearestOriginalMaskIoU:nearest,styleDistance:style,qualifiedGeometry:hard,distinctFromRetainedSilhouettes:novel,
    preferenceInfluence:preference,loss};attempts.push(receipt);
   if(hard&&novel&&(!best||loss<best.loss))best={mask,profile,measured,nearest,loss,receipt};
  }
  if(!best)return null;
  const p=rows[best.profile.ai],originalHue=hue(p.pigments[0]),harmonizedHue=global.toneConstrained?(global.tone==='warm'?28:195)+(originalHue%37)-18:originalHue,
   baseHue=explicitHue??harmonizedHue,pigment=explicitHue===null&&!global.toneConstrained?p.pigments[0]:'hsl('+baseHue+',65%,'+(global.ground==='dark'?58:43)+'%)';
  const cv=document.createElement('canvas');cv.width=cv.height=192;const c=cv.getContext('2d',{willReadFrequently:true});c.fillStyle=pigment;
  for(let y=0;y<N;y++)for(let x=0;x<N;x++)if(best.mask[y*N+x])c.fillRect(x*3,y*3,3,3);
  const actual=c.getImageData(0,0,192,192).data;
  // Re-observe the actual materialized raster before admitting the learned
  // candidate to the composition engine.
  const observed=new Uint8Array(S);for(let y=0;y<N;y++)for(let x=0;x<N;x++)observed[y*N+x]=actual[((y*3+1)*192+x*3+1)*4+3]>100?1:0;
  if(iou(observed,best.mask)<.999)throw Error('Learned contour materialization changed the selected geometry.');
  return{asset:{name:node.id,png:cv.toDataURL('image/png').split(',')[1]},program:{id:node.id,label:node.label,meaning:m,ink:pigment,baseHue,sourcePigment:p.pigments[0],sourceHue:originalHue,paletteAdaptedToObjective:global.toneConstrained||explicitHue!==null,generatedOriginalProgram:true,realWorldLikenessEstablished:false,
   learnedContourOperatorsUsed:true,learnedModelDigest:vocabulary.digest,sourceBasis:best.receipt.sourceBasis,selectedOperator:best.profile,actualTopology:{...descriptors(observed),...(typeof CVConceptual==='undefined'?{}:CVConceptual.observedTopology(observed,N,N,best.mask.aperturePrograms||[]))},nearestOriginalMaskIoU:best.nearest,attempts,
   exactSourceNameConceptHypothesis:target!==null?rows[target].sourceName:null,sourceNameDoesNotEstablishObjectIdentity:true,geometryNoveltyMeasuredNotArtisticQuality:true,actualRasterMaterializationObserved:true}};
 }
 return{learn,reopen,synthesize,descriptors,pack,unpack};
})();
