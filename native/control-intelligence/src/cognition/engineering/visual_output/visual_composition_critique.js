// Independent raster-based visual critique and bounded compositional search.
// This measures the *painted SVG*, not the producer's predicted glyph masks.
const CVCompositionCritique=(()=>{
 const N=176,cl=(v,a,b)=>Math.max(a,Math.min(b,v)),ns='http://www.w3.org/2000/svg';
 const near=(a,b)=>Math.hypot(a[0]-b[0],a[1]-b[1],a[2]-b[2]);
 const luminance=(r,g,b)=>[r,g,b].map(v=>{v/=255;return v<=.04045?v/12.92:((v+.055)/1.055)**2.4;}).reduce((a,v,i)=>a+v*[.2126,.7152,.0722][i],0);
 const sourceSpans=(text,re)=>[...text.matchAll(re)].map(m=>({start:m.index,end:m.index+m[0].length,text:m[0]}));
 function intent(m){const text=m.source,issues=[],cues=[];
  const options={balance:/\b(?:balanced|symmetrical|harmonious|stable)\b/gi,dynamic:/\b(?:dynamic|dramatic|energetic|asymmetric|movement)\b/gi,quiet:/\b(?:minimal|minimalist|quiet|calm|restrained|airy|spacious)\b/gi,hierarchy:/\b(?:focal point|focal|emphasis|dominant|prominent|centerpiece|centrepiece)\b/gi};
  const a={};for(const[k,re]of Object.entries(options)){for(const s of sourceSpans(text,re)){const prefix=text.slice(Math.max(0,s.start-32),s.start);if(/\b(?:not|no|avoid|without)\s+(?:a\s+|too\s+)?$/i.test(prefix)){issues.push({kind:'negative-composition-cue',source:s});continue;}(a[k]??=[]).push(s);cues.push({kind:k,...s});}}
  const explicit=[];for(const n of m.nodes){const name=n.label.toLowerCase();for(const s of a.hierarchy||[]){const window=text.slice(Math.max(0,s.start-65),Math.min(text.length,s.end+65)).toLowerCase();if(window.includes(name))explicit.push(n.id);}}
  const focal=[...new Set(explicit)];let mode=a.dynamic&&!a.balance?'dynamic':a.quiet?'quiet':a.balance?'balanced':'coherent';if(a.dynamic&&a.balance)issues.push({kind:'competing-visual-conventions',sourceSpans:[...a.dynamic,...a.balance]});
  const focus=focal.length===1?focal[0]:null;if(focal.length>1)issues.push({kind:'ambiguous-focal-concept',candidates:focal});
  return{mode,focus,cues,issues,reserve:m.p.reserve||null,interpretation:'heuristic composition goals; not a complete interpretation or subjective quality assessment'};
 }
 async function pixels(svg){const view=svg.viewBox.baseVal,w=N,h=Math.max(48,Math.min(256,Math.round(N*view.height/view.width)));const serialized=new XMLSerializer().serializeToString(svg),url=URL.createObjectURL(new Blob([serialized],{type:'image/svg+xml;charset=utf-8'}));
  try{const img=new Image();img.src=url;await img.decode();const canvas=document.createElement('canvas');canvas.width=w;canvas.height=h;const c=canvas.getContext('2d',{willReadFrequently:true});c.drawImage(img,0,0,w,h);return{w,h,p:c.getImageData(0,0,w,h).data};}finally{URL.revokeObjectURL(url);}
 }
 function sample(b){const indices=[0,b.w-1,(b.h-1)*b.w,b.w*b.h-1];const colors=indices.map(i=>[b.p[i*4],b.p[i*4+1],b.p[i*4+2]]);return colors.sort((a,c)=>colors.reduce((v,x)=>v+near(a,x),0)-colors.reduce((v,x)=>v+near(c,x),0))[0];}
 function inspect(b){const {p,w,h}=b,bg=sample(b),bgL=luminance(...bg),fg=new Uint8Array(w*h),edge=new Float32Array(w*h),quadrants=[0,0,0,0],tiles=Array(16).fill(0);let area=0,xsum=0,ysum=0,edgeSum=0,visibleContrast=0,left=w,right=-1,top=h,bottom=-1,border=0;
  for(let y=0;y<h;y++)for(let x=0;x<w;x++){const i=y*w+x,j=i*4,alpha=p[j+3]/255,color=[p[j],p[j+1],p[j+2]],d=near(color,bg)*alpha;if(d<20)continue;fg[i]=1;area++;left=Math.min(left,x);right=Math.max(right,x);top=Math.min(top,y);bottom=Math.max(bottom,y);if(x<3||x>=w-3||y<3||y>=h-3)border++;
   const l=luminance(...color),ratio=(Math.max(l,bgL)+.05)/(Math.min(l,bgL)+.05);visibleContrast+=ratio;
   let noise=0;if(x>0)noise+=near(color,[p[j-4],p[j-3],p[j-2]])/441;if(y>0){const k=j-4*w;noise+=near(color,[p[k],p[k+1],p[k+2]])/441;}const weight=.35+d/441+noise;edge[i]=weight;edgeSum+=weight;xsum+=weight*(x+.5)/w;ysum+=weight*(y+.5)/h;quadrants[(y>=h/2?2:0)+(x>=w/2?1:0)]+=weight;tiles[Math.min(3,Math.floor(y*4/h))*4+Math.min(3,Math.floor(x*4/w))]+=weight;
  }
  if(!area)return null;return {rasterWidth:w,rasterHeight:h,foregroundPixels:area,foregroundFraction:area/(w*h),backgroundRgb:bg,weightedSaliencyCenter:[xsum/edgeSum,ysum/edgeSum],foregroundBounds:[left/w,top/h,(right+1)/w,(bottom+1)/h],borderForegroundFraction:border/area,averageForegroundContrast:visibleContrast/area,quadrantWeights:quadrants.map(v=>v/edgeSum),spatialSaliencyWeights:tiles.map(v=>v/edgeSum),saliencyTotal:edgeSum,fg,edge};
 }
 function proof(m){const{fg,edge,...rest}=m;return rest;}
 function transformed(svg,op){const clone=svg.cloneNode(true),w=svg.viewBox.baseVal.width,h=svg.viewBox.baseVal.height,g=document.createElementNS(ns,'g');g.dataset.compositionFraming='true';const s=op.scale;g.setAttribute('transform',`translate(${w*(op.x-s*.5)} ${h*(op.y-s*.5)}) scale(${s})`);for(const n of [...clone.children])if(n.localName==='g')g.append(n);clone.append(g);return clone;}
 // The independently painted contribution of each concept is measured by
 // rendering the same actual artwork with just that layer omitted.
 async function layerProof(svg,base,ids){const rows=[];for(const id of ids){const clone=svg.cloneNode(true);const target=[...clone.querySelectorAll('[data-concept]')].find(n=>n.dataset.concept===id);if(!target)continue;target.remove();const b=await pixels(clone);let count=0,salience=0,x0=b.w,y0=b.h,x1=-1,y1=-1;for(let i=0;i<b.w*b.h;i++){const j=i*4;if(Math.hypot(b.p[j]-base.p[j],b.p[j+1]-base.p[j+1],b.p[j+2]-base.p[j+2])<=20)continue;count++;salience+=base.metrics.edge[i];const x=i%b.w,y=Math.floor(i/b.w);x0=Math.min(x,x0);x1=Math.max(x,x1);y0=Math.min(y,y0);y1=Math.max(y,y1);}
   rows.push({id,independentlyPaintedContributionPixels:count,visibleSaliencyShare:salience/base.metrics.saliencyTotal,bounds:count?[x0/b.w,y0/b.h,(x1+1)/b.w,(y1+1)/b.h]:null});}return rows;}
 function loss(r,goals){const b=r.foregroundBounds,c=r.weightedSaliencyCenter,margin=Math.min(b[0],b[1],1-b[2],1-b[3]),target=goals.mode==='quiet'?.27:goals.mode==='dynamic'?.48:.40,center=Math.hypot(c[0]-.5,c[1]-.5),dynamic=Math.min(Math.hypot(c[0]-1/3,c[1]-1/3),Math.hypot(c[0]-2/3,c[1]-1/3),Math.hypot(c[0]-1/3,c[1]-2/3),Math.hypot(c[0]-2/3,c[1]-2/3));return r.borderForegroundFraction*12+Math.max(0,.045-margin)*8+Math.abs(r.foregroundFraction-target)*1.25+(goals.mode==='dynamic'?dynamic:center)*2+Math.max(0,2.4-r.averageForegroundContrast)*.25;}
 async function refine(svg,m,{allow=true}={}){const goals=intent(m),first=await pixels(svg),metrics=inspect(first);if(!metrics)return{svg,report:{state:'no-painted-foreground',qualityEstablished:false}};first.metrics=metrics;
  const ids=m.nodes.map(n=>n.id),initialLayers=await layerProof(svg,first,ids),baseLoss=loss(metrics,goals),alternatives=[];let best={svg,metrics,loss:baseLoss,op:{scale:1,x:.5,y:.5},layers:initialLayers};
  // Whole-artwork similarity transforms preserve paired spatial topology and
  // exact source program identities. Reserved/reference layout remains fixed.
  const fixed=!allow||!!goals.reserve||m.conditionalSourceLayoutTransfers?.length>0||goals.issues.length>0;
  if(!fixed){const scales=goals.mode==='quiet'?[.82,.91]:[.86,.94,1.04],centers=goals.mode==='dynamic'?[[.40,.43],[.60,.43],[.43,.59],[.57,.59]]:[[.5,.5],[cl(1-metrics.weightedSaliencyCenter[0],.44,.56),cl(1-metrics.weightedSaliencyCenter[1],.44,.56)]];
   for(const scale of scales)for(const [x,y]of centers){const op={scale,x,y},candidate=transformed(svg,op),raw=await pixels(candidate),r=inspect(raw);if(!r)continue;raw.metrics=r;const l=loss(r,goals);let accepted=false,reason='not-better-than-current';
    if(l+.012<best.loss&&r.borderForegroundFraction<=metrics.borderForegroundFraction+.002){const layers=await layerProof(candidate,raw,ids);const preserved=initialLayers.every(a=>{const b=layers.find(v=>v.id===a.id);return a.independentlyPaintedContributionPixels===0||b&&b.independentlyPaintedContributionPixels>=Math.max(2,a.independentlyPaintedContributionPixels*scale*scale*.72);});if(preserved){best={svg:candidate,metrics:r,loss:l,op,layers};accepted=true;reason='independent-pixel-score-and-contribution-preservation';}else reason='painted-concept-contribution-loss';}
    alternatives.push({op,score:l,actualRaster:proof(r),acceptedDuringSearch:accepted,reason});}
  }
  const focal=goals.focus?best.layers.find(v=>v.id===goals.focus):null;return{svg:best.svg,report:{schema:'asterion.control.independent-composition-critique/1',state:'actual-paint-measured',originalObjective:m.source,goals,baselineMeasurement:proof(metrics),baselineLayerContributions:initialLayers,baselineLoss:baseLoss,candidateMeasurements:alternatives,selectedTransform:best.op,selectedLoss:best.loss,selectedMeasurement:proof(best.metrics),selectedLayerContributions:best.layers,actualRasterRenderedAndMeasured:true,measuredImprovement:best.loss+.012<baseLoss,framingSearchSuppressed:fixed,focusAssessment:focal?{conceptId:focal.id,saliencyShare:focal.visibleSaliencyShare,dominantByMeasuredContribution:best.layers.every(v=>v.visibleSaliencyShare<=focal.visibleSaliencyShare),objectiveFulfillmentEstablished:false}:null,sourceProgramsRetained:true,relativeGeometryPreservedByCommonSimilarity:true,objectiveFulfillmentEstablished:false,professionalQualityEstablished:false,externalEffectsAuthorized:false}};
 }
 return{intent,inspect,refine};
})();
