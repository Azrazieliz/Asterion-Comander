// Independent raster-based visual critique and bounded compositional search.
// This measures the *painted SVG*, not the producer's predicted glyph masks.
const CVCompositionCritique=(()=>{
 const N=176,cl=(v,a,b)=>Math.max(a,Math.min(b,v)),ns='http://www.w3.org/2000/svg';
 const near=(a,b)=>Math.hypot(a[0]-b[0],a[1]-b[1],a[2]-b[2]);
 const luminance=(r,g,b)=>[r,g,b].map(v=>{v/=255;return v<=.04045?v/12.92:((v+.055)/1.055)**2.4;}).reduce((a,v,i)=>a+v*[.2126,.7152,.0722][i],0);
 const sourceSpans=(text,re)=>[...text.matchAll(re)].map(m=>({start:m.index,end:m.index+m[0].length,text:m[0]}));
 function intent(m){const text=[m.brief,m.source].filter((v,i,a)=>v&&a.indexOf(v)===i).join('\n'),issues=[],cues=[];
  const options={balance:/\b(?:balanced|symmetrical|harmonious|stable)\b/gi,dynamic:/\b(?:dynamic|dramatic|energetic|asymmetric|movement)\b/gi,quiet:/\b(?:minimal|minimalist|quiet|calm|restrained|airy|spacious)\b/gi,hierarchy:/\b(?:focal point|focal|emphasis|dominant|prominent|centerpiece|centrepiece)\b/gi};
  const a={};for(const[k,re]of Object.entries(options)){for(const s of sourceSpans(text,re)){const prefix=text.slice(Math.max(0,s.start-32),s.start);if(/\b(?:not|no|avoid|without)\s+(?:a\s+|too\s+)?$/i.test(prefix)){issues.push({kind:'negative-composition-cue',source:s});continue;}(a[k]??=[]).push(s);cues.push({kind:k,...s});}}
  const explicit=[],resolution=[];for(const cue of a.hierarchy||[]){
   const left=text.slice(0,cue.start),right=text.slice(cue.end),start=Math.max(left.lastIndexOf('.'),left.lastIndexOf(';'),left.lastIndexOf('\n'))+1,end=[right.indexOf('.'),right.indexOf(';'),right.indexOf('\n')].filter(x=>x>=0).reduce((a,b)=>Math.min(a,b),right.length)+cue.end;
   const mentions=[];for(const n of m.nodes){const name=n.label.trim();if(!name)continue;const escaped=name.replace(/[.*+?^${}()|[\]\\]/g,'\\$&'),re=new RegExp('(?:^|[^\\p{L}\\p{N}])('+escaped+')(?![\\p{L}\\p{N}])','giu');for(const match of text.slice(start,end).matchAll(re)){const begin=start+match.index+match[0].length-match[1].length,finish=begin+match[1].length;if(finish<=cue.start||begin>=cue.end){const gap=finish<=cue.start?text.slice(finish,cue.start):text.slice(cue.end,begin);if(gap.length<=45&&!/[;,]/.test(gap))mentions.push({id:n.id,source:{start:begin,end:finish,text:match[1]},gap,side:finish<=cue.start?'before':'after',distance:gap.trim().length});}}}
   const scored=mentions.map(x=>({...x,score:x.distance+(/\b(?:and|or|but|than|beside|with)\b/i.test(x.gap)?18:0)})).sort((a,b)=>a.score-b.score);
   const best=scored[0],rival=scored.find(x=>x.id!==best?.id),unique=best&&(!rival||rival.score-best.score>=7);
   if(unique){explicit.push(best.id);resolution.push({cue,originalConceptMention:best.source,conceptId:best.id,exactSourcePhrase:true,conditionalIntentBinding:true});}else if(best)issues.push({kind:'ambiguous-focal-cue-attachment',source:cue,candidateSourceMentions:scored.slice(0,4)});
  }
  const focal=[...new Set(explicit)];let mode=a.dynamic&&!a.balance?'dynamic':a.quiet?'quiet':a.balance?'balanced':'coherent';if(a.dynamic&&a.balance)issues.push({kind:'competing-visual-conventions',sourceSpans:[...a.dynamic,...a.balance]});
  const focus=focal.length===1?focal[0]:null;if(focal.length>1)issues.push({kind:'ambiguous-focal-concept',candidates:focal});
  return{mode,focus,cues,sourceFocalAttachment:resolution,issues,reserve:m.p.reserve||null,interpretation:'heuristic composition goals; not a complete interpretation or subjective quality assessment'};
 }
 async function pixels(svg){const view=svg.viewBox.baseVal,w=N,h=Math.max(48,Math.min(256,Math.round(N*view.height/view.width)));const serialized=new XMLSerializer().serializeToString(svg),url=URL.createObjectURL(new Blob([serialized],{type:'image/svg+xml;charset=utf-8'}));
  try{const img=new Image();img.src=url;await img.decode();const canvas=document.createElement('canvas');canvas.width=w;canvas.height=h;const c=canvas.getContext('2d',{willReadFrequently:true});c.drawImage(img,0,0,w,h);return{w,h,p:c.getImageData(0,0,w,h).data};}finally{URL.revokeObjectURL(url);}
 }
 function sample(b){const indices=[0,b.w-1,(b.h-1)*b.w,b.w*b.h-1];const colors=indices.map(i=>[b.p[i*4],b.p[i*4+1],b.p[i*4+2]]);return colors.sort((a,c)=>colors.reduce((v,x)=>v+near(a,x),0)-colors.reduce((v,x)=>v+near(c,x),0))[0];}
 function inspect(b){const {p,w,h}=b,bg=sample(b),bgL=luminance(...bg),fg=new Uint8Array(w*h),edge=new Float32Array(w*h),quadrants=[0,0,0,0],tiles=Array(16).fill(0);let chromaSum=0,neighborEnergy=0,area=0,xsum=0,ysum=0,edgeSum=0,visibleContrast=0,left=w,right=-1,top=h,bottom=-1,border=0;
  for(let y=0;y<h;y++)for(let x=0;x<w;x++){const i=y*w+x,j=i*4,alpha=p[j+3]/255,color=[p[j],p[j+1],p[j+2]],d=near(color,bg)*alpha;if(d<20)continue;fg[i]=1;area++;left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);if(x<3||x>=w-3||y<3||y>=h-3)border++;
   const l=luminance(...color),ratio=(Math.max(l,bgL)+.05)/(Math.min(l,bgL)+.05);visibleContrast+=ratio;
   let noise=0;if(x>0)noise+=near(color,[p[j-4],p[j-3],p[j-2]])/441;if(y>0){const k=j-4*w;noise+=near(color,[p[k],p[k+1],p[k+2]])/441;}const hi=Math.max(...color)/255,lo=Math.min(...color)/255;chromaSum+=hi>0?(hi-lo)/hi:0;neighborEnergy+=noise*.5;const weight=.35+d/441+noise;edge[i]=weight;edgeSum+=weight;xsum+=weight*(x+.5)/w;ysum+=weight*(y+.5)/h;quadrants[(y>=h/2?2:0)+(x>=w/2?1:0)]+=weight;tiles[Math.min(3,Math.floor(y*4/h))*4+Math.min(3,Math.floor(x*4/w))]+=weight;
  }
  if(!area)return null;return {rasterWidth:w,rasterHeight:h,foregroundPixels:area,foregroundFraction:area/(w*h),backgroundRgb:bg,weightedSaliencyCenter:[xsum/edgeSum,ysum/edgeSum],foregroundBounds:[left/w,top/h,(right+1)/w,(bottom+1)/h],borderForegroundFraction:border/area,averageForegroundContrast:visibleContrast/area,meanForegroundSaturation:chromaSum/area,meanForegroundNeighborDifference:neighborEnergy/area,quadrantWeights:quadrants.map(v=>v/edgeSum),spatialSaliencyWeights:tiles.map(v=>v/edgeSum),saliencyTotal:edgeSum,fg,edge};
 }
 function proof(m){const{fg,edge,...rest}=m;return rest;}
 function transformed(svg,op){const clone=svg.cloneNode(true),w=svg.viewBox.baseVal.width,h=svg.viewBox.baseVal.height,g=document.createElementNS(ns,'g');g.dataset.compositionFraming='true';const s=op.scale;g.setAttribute('transform',`translate(${w*(op.x-s*.5)} ${h*(op.y-s*.5)}) scale(${s})`);for(const n of [...clone.children])if(n.localName==='g')g.append(n);clone.append(g);return clone;}
 // The independently painted contribution of each concept is measured by
 // rendering the same actual artwork with just that layer omitted.
 async function layerProof(svg,base,ids,attribute='concept'){const rows=[];for(const id of ids){const clone=svg.cloneNode(true);const target=[...clone.querySelectorAll('[data-'+attribute+']')].find(n=>n.getAttribute('data-'+attribute)===id);if(!target)continue;target.remove();const b=await pixels(clone);let count=0,salience=0,x0=b.w,y0=b.h,x1=-1,y1=-1;for(let i=0;i<b.w*b.h;i++){const j=i*4;if(Math.hypot(b.p[j]-base.p[j],b.p[j+1]-base.p[j+1],b.p[j+2]-base.p[j+2])<=20)continue;count++;salience+=base.metrics.edge[i];const x=i%b.w,y=Math.floor(i/b.w);x0=Math.min(x,x0);x1=Math.max(x,x1);y0=Math.min(y,y0);y1=Math.max(y,y1);}
   rows.push({id,independentlyPaintedContributionPixels:count,visibleSaliencyShare:salience/base.metrics.saliencyTotal,bounds:count?[x0/b.w,y0/b.h,(x1+1)/b.w,(y1+1)/b.h]:null});}return rows;}
 function loss(r,goals){const b=r.foregroundBounds,c=r.weightedSaliencyCenter,margin=Math.min(b[0],b[1],1-b[2],1-b[3]),target=goals.expressive?.hasExplicitExpressiveIntent?goals.expressive.conditionalTargetForegroundFraction:goals.mode==='quiet'?.27:goals.mode==='dynamic'?.48:.40,center=Math.hypot(c[0]-.5,c[1]-.5),dynamic=Math.min(Math.hypot(c[0]-1/3,c[1]-1/3),Math.hypot(c[0]-2/3,c[1]-1/3),Math.hypot(c[0]-1/3,c[1]-2/3),Math.hypot(c[0]-2/3,c[1]-2/3));return r.borderForegroundFraction*12+Math.max(0,.045-margin)*8+Math.abs(r.foregroundFraction-target)*1.25+(goals.mode==='dynamic'?dynamic:center)*2+Math.max(0,2.4-r.averageForegroundContrast)*.25+CVExpressiveComposition.evaluate(goals.expressive,r).loss*.8;}

 // Semantic focal hierarchy is measured through real independent layer
 // subtraction. Modify only unconstrained pigment stops, never shape, text,
 // relationship strokes, source-reference geometry or the requested palette.
 function colorHex(value){return /^#[0-9a-f]{6}$/i.test(value||'')?[1,3,5].map(i=>parseInt(value.slice(i,i+2),16)):null;}
 function hsl(rgb){const [r,g,b]=rgb.map(v=>v/255),max=Math.max(r,g,b),min=Math.min(r,g,b),d=max-min,l=(max+min)/2;let h=0;if(d){h=(max===r?(g-b)/d+(g<b?6:0):max===g?(b-r)/d+2:(r-g)/d+4)/6;}return[h,d?d/(1-Math.abs(2*l-1)):0,l];}
 function pigment([h,s,l]){const a=s*Math.min(l,1-l),f=n=>{const k=(n+h*12)%12;return Math.round(255*(l-a*Math.max(-1,Math.min(k-3,9-k,1))));};return '#'+[f(0),f(8),f(4)].map(x=>cl(x,0,255).toString(16).padStart(2,'0')).join('');}
 function sourceLocked(n,m){return !!(n.meaning?.explicitColor||n.referenceAnchors?.length||n.referenceAmbiguity?.length||['metallic','translucent'].includes(n.meaning?.material)||n.modifiers?.some(v=>['dark','light','bright','pale','vivid','muted','black','white'].includes(v)));}
 function paletteLocked(m){return /\b(?:exact|identical|same|retain|preserve|reference)\b[^.!?]{0,40}\b(?:color|colour|palette|pigment|lighting|tone)\b|\b(?:monochrome|black and white|grayscale|greyscale|black-and-white)\b/i.test(m.source);}
 function focalLoss(layers,focus){const f=layers.find(v=>v.id===focus);if(!f)return null;const rival=Math.max(0,...layers.filter(x=>x.id!==focus).map(x=>x.visibleSaliencyShare));return {focus:f.visibleSaliencyShare,rival,deficit:Math.max(0,rival+.075-f.visibleSaliencyShare)};}
 function toneRevision(svg,m,focus,op,bg){
  const clone=svg.cloneNode(true),changed=[],modelById=new Map(m.nodes.map(n=>[n.id,n])),bgL=hsl(bg)[2],targets=new Set(op.targets);
  // A gradient is only edited if owned by this actual layer and unshared.
  const ownership=new Map();for(const n of clone.querySelectorAll('[data-concept]'))for(const path of n.querySelectorAll('[fill],[stroke]'))for(const attr of ['fill','stroke']){const match=/^url\(#([^)]*)\)$/.exec(path.getAttribute(attr)||'');if(match){const a=ownership.get(match[1])||new Set();a.add(n.dataset.concept);ownership.set(match[1],a);}}
  const change=(node,attr,id,focusTarget)=>{const prior=node.getAttribute(attr),rgb=colorHex(prior);if(!rgb)return;const base=hsl(rgb),sign=base[2]>=bgL?1:-1,target=focusTarget?cl(base[2]+sign*op.amount,.12,.88):cl(bgL+(base[2]-bgL)*(1-op.amount),.12,.88),next=pigment([base[0],base[1],target]);
   if(next!==prior){node.setAttribute(attr,next);changed.push({conceptId:id,element:node.localName,attribute:attr,originalPigment:prior,revisedPigment:next,originalHue:base[0],lightnessDelta:target-base[2]});}};
  for(const g of clone.querySelectorAll('[data-concept]')){const id=g.dataset.concept;if(!targets.has(id)||sourceLocked(modelById.get(id)||{},m))continue;
   const focused=id===focus;
   for(const node of g.querySelectorAll('[fill],[stroke]'))for(const attr of ['fill','stroke']){const value=node.getAttribute(attr),match=/^url\(#([^)]*)\)$/.exec(value||'');if(match&&ownership.get(match[1])?.size===1){const grad=[...clone.querySelectorAll('linearGradient,radialGradient')].find(x=>x.id===match[1]);if(grad&&!grad.dataset.focalToneRevised){for(const stop of grad.querySelectorAll('stop'))change(stop,'stop-color',id,focused);grad.dataset.focalToneRevised='true';}}else if(!match)change(node,attr,id,focused);}
  }
  return{svg:clone,changed};
 }
 async function reviseHierarchy(best,m,goals,ids,initialLayers,fixed){
  const initial=focalLoss(best.layers,goals.focus),report={state:'not-requested',focus:goals.focus,baselineFocalEvidence:initial,alternatives:[],selectedPigmentEdits:[],actualObjectiveFulfillmentEstablished:false};
  if(!goals.focus||!initial)return{best,report};if(fixed||paletteLocked(m)){report.state='source-appearance-or-framing-protected';return{best,report};}
  if(initial.deficit<=0){report.state='leading-focus-already-exposed';return{best,report};}
  const focusNode=m.nodes.find(n=>n.id===goals.focus),rivals=best.layers.filter(x=>x.id!==goals.focus&&x.visibleSaliencyShare>=initial.focus*.75&&!sourceLocked(m.nodes.find(n=>n.id===x.id)||{},m)).sort((a,b)=>b.visibleSaliencyShare-a.visibleSaliencyShare);
  const allowFocus=focusNode&&!sourceLocked(focusNode,m),proposals=[];
  // Derive correction amplitude from the actual saliency deficit rather than
  // selecting a canned style. The operation varies with the measured rival.
  const amount=cl(initial.deficit*.5,.035,.16);
  if(allowFocus)proposals.push({targets:[goals.focus],amount});
  if(rivals.length)proposals.push({targets:rivals.slice(0,3).map(v=>v.id),amount});
  if(allowFocus&&rivals.length)proposals.push({targets:[goals.focus,...rivals.slice(0,3).map(v=>v.id)],amount:amount*.78});
  if(!proposals.length){report.state='no-unconstrained-pigment-targets';return{best,report};}
  const original=best;let elected=best,chosen=[],selected=initial;
  for(const op of proposals){const revision=toneRevision(original.svg,m,goals.focus,op,original.metrics.backgroundRgb);if(!revision.changed.length)continue;
   const raster=await pixels(revision.svg),metrics=inspect(raster);if(!metrics)continue;raster.metrics=metrics;
   const layers=await layerProof(revision.svg,raster,ids),evidence=focalLoss(layers,goals.focus);
   // Each actual visible semantic layer survives, including non-target
   // relationships and geometry. No gain by making every rival disappear.
   const preserved=original.layers.every(a=>{const b=layers.find(x=>x.id===a.id);return a.independentlyPaintedContributionPixels===0||b&&b.independentlyPaintedContributionPixels>=Math.max(2,.88*a.independentlyPaintedContributionPixels);});
   const compositionPreserved=metrics.borderForegroundFraction<=original.metrics.borderForegroundFraction+.002&&metrics.foregroundFraction>=original.metrics.foregroundFraction*.92&&metrics.averageForegroundContrast>=original.metrics.averageForegroundContrast*.83;
   const improved=evidence&&evidence.deficit<selected.deficit-.012;
   const accepted=preserved&&compositionPreserved&&improved;
   report.alternatives.push({operation:op,actualPigmentEdits:revision.changed,actualRenderedFocalEvidence:evidence,actualRenderedLayerContributions:layers,actualRenderedComposition:proof(metrics),preservedMeasuredLayerVisibility:preserved,preservedMeasuredComposition:compositionPreserved,accepted});
   if(accepted){selected=evidence;chosen=revision.changed;elected={...original,svg:revision.svg,metrics,layers,loss:loss(metrics,goals)};}
  }
  report.state=chosen.length?'actual-focal-hierarchy-improved':'no-qualified-focal-revision';report.selectedPigmentEdits=chosen;report.selectedFocalEvidence=selected;report.measuredImprovement=chosen.length>0;
  report.geometryPathDataUnchanged=true;return{best:elected,report};
 }
 async function refine(svg,m,{allow=true}={}){const goals={...intent(m),expressive:m.expressivePlan||CVExpressiveComposition.compile(m)},first=await pixels(svg),metrics=inspect(first);if(!metrics)return{svg,report:{state:'no-painted-foreground',qualityEstablished:false}};first.metrics=metrics;
  const ids=m.nodes.map(n=>n.id),initialLayers=await layerProof(svg,first,ids),baseLoss=loss(metrics,goals),alternatives=[];let best={svg,metrics,loss:baseLoss,op:{scale:1,x:.5,y:.5},layers:initialLayers};
  // Whole-artwork similarity transforms preserve paired spatial topology and
  // exact source program identities. Reserved/reference layout remains fixed.
  const fixed=!allow||!!goals.reserve||m.conditionalSourceLayoutTransfers?.length>0||goals.issues.length>0;
  if(!fixed){const scales=goals.mode==='quiet'?[.82,.91]:[.86,.94,1.04],centers=goals.mode==='dynamic'?[[.40,.43],[.60,.43],[.43,.59],[.57,.59]]:[[.5,.5],[cl(1-metrics.weightedSaliencyCenter[0],.44,.56),cl(1-metrics.weightedSaliencyCenter[1],.44,.56)]];
   for(const scale of scales)for(const [x,y]of centers){const op={scale,x,y},candidate=transformed(svg,op),raw=await pixels(candidate),r=inspect(raw);if(!r)continue;raw.metrics=r;const l=loss(r,goals);let accepted=false,reason='not-better-than-current';
    if(l+.012<best.loss&&r.borderForegroundFraction<=metrics.borderForegroundFraction+.002){const layers=await layerProof(candidate,raw,ids);const preserved=initialLayers.every(a=>{const b=layers.find(v=>v.id===a.id);return a.independentlyPaintedContributionPixels===0||b&&b.independentlyPaintedContributionPixels>=Math.max(2,a.independentlyPaintedContributionPixels*scale*scale*.72);});if(preserved){best={svg:candidate,metrics:r,loss:l,op,layers};accepted=true;reason='independent-pixel-score-and-contribution-preservation';}else reason='painted-concept-contribution-loss';}
    alternatives.push({op,score:l,actualRaster:proof(r),acceptedDuringSearch:accepted,reason});}
  }
  const hierarchy=await reviseHierarchy(best,m,goals,ids,initialLayers,fixed);best=hierarchy.best;
  const finalRelationIds=[...best.svg.querySelectorAll('[data-conceptual-relation]')].map(n=>n.getAttribute('data-conceptual-relation')),finalRelationPixels=finalRelationIds.length?await pixels(best.svg):null;if(finalRelationPixels)finalRelationPixels.metrics=best.metrics;const actualRelationContributions=finalRelationPixels?await layerProof(best.svg,finalRelationPixels,finalRelationIds,'conceptual-relation'):[];const focal=goals.focus?best.layers.find(v=>v.id===goals.focus):null;return{svg:best.svg,report:{schema:'asterion.control.independent-composition-critique/1',state:'actual-paint-measured',originalObjective:m.source,goals,baselineMeasurement:proof(metrics),actualExpressiveBaselineObservation:CVExpressiveComposition.evaluate(goals.expressive,metrics),actualExpressiveFinalObservation:CVExpressiveComposition.evaluate(goals.expressive,best.metrics),baselineLayerContributions:initialLayers,baselineLoss:baseLoss,candidateMeasurements:alternatives,selectedTransform:best.op,selectedLoss:best.loss,selectedMeasurement:proof(best.metrics),selectedLayerContributions:best.layers,actualRelationContributions,independentSemanticFocalHierarchy:hierarchy.report,actualRasterRenderedAndMeasured:true,measuredImprovement:best.loss+.012<baseLoss||hierarchy.report.measuredImprovement===true,framingSearchSuppressed:fixed,focusAssessment:focal?{conceptId:focal.id,saliencyShare:focal.visibleSaliencyShare,dominantByMeasuredContribution:best.layers.every(v=>v.visibleSaliencyShare<=focal.visibleSaliencyShare),objectiveFulfillmentEstablished:false}:null,sourceProgramsRetained:true,relativeGeometryPreservedByCommonSimilarity:true,objectiveFulfillmentEstablished:false,professionalQualityEstablished:false,externalEffectsAuthorized:false}};
 }
 return{intent,inspect,refine};
})();
