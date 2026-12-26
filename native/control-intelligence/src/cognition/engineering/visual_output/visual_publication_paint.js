// Independent local raster inspection of authored pages. Compare actual
// painted text against a separate render with all text omitted. Geometry,
// source coverage, contrast and measured paint remain independent criteria.
const CVPublicationPaint=(()=>{
 const lum=(r,g,b)=>[r,g,b].map(v=>{v/=255;return v<=.04045?v/12.92:((v+.055)/1.055)**2.4;}).reduce((a,v,i)=>a+v*[.2126,.7152,.0722][i],0),contrast=(a,b)=>(Math.max(a,b)+.05)/(Math.min(a,b)+.05);
 async function raster(svg,width=640){const v=svg.viewBox.baseVal,w=Math.min(width,Math.ceil(v.width)),h=Math.max(1,Math.round(w*v.height/v.width)),source=new XMLSerializer().serializeToString(svg),url=URL.createObjectURL(new Blob([source],{type:'image/svg+xml;charset=utf-8'}));try{const img=new Image();img.src=url;await img.decode();const canvas=document.createElement('canvas');canvas.width=w;canvas.height=h;const c=canvas.getContext('2d',{willReadFrequently:true});c.drawImage(img,0,0,w,h);return{canvas,w,h,p:c.getImageData(0,0,w,h).data};}finally{URL.revokeObjectURL(url);}}
 function selection(svgs,limit=6,priorityPages=[]){
  if(svgs.length<=limit)return svgs.map((_,i)=>i);
  const chosen=new Set([0,svgs.length-1,Math.floor(svgs.length/2)]);
  for(const page of priorityPages){if(chosen.size>=limit)break;if(Number.isInteger(page)&&page>=1&&page<=svgs.length)chosen.add(page-1);}
  const ranked=svgs.map((s,i)=>({i,count:s.querySelectorAll('text').length})).sort((a,b)=>b.count-a.count);
  for(const r of ranked){if(chosen.size>=limit)break;chosen.add(r.i);}
  return[...chosen].sort((a,b)=>a-b);
 }
 function pagePixelEvidence(svg,base,without,index){
  const v=svg.viewBox.baseVal,sx=base.w/v.width,sy=base.h/v.height,blocks=new Map(),rows=[];let totalPainted=0;
  for(const t of svg.querySelectorAll('text')){
   if(!t.textContent.trim())continue;const b=t.getBBox(),g=t.closest('[data-source-block]'),arg=t.closest('[data-argument-claim-id]'),rel=t.closest('[data-argument-relation-id]'),atlasNode=t.closest('[data-atlas-node]'),atlasPredicate=t.closest('[data-atlas-predicate]'),atlasMatrix=t.closest('[data-atlas-matrix-edge]'),briefing=t.closest('[data-briefing-claim]'),quant=t.closest('[data-quantitative-observation]'),context=t.closest('[data-document-context-navigation]'),sourceId=g?.dataset.sourceBlock||null;
   const sourceKind=context?'generated-source-context-navigation':briefing?'source-briefing-proposition':quant?'source-quantitative-observation':sourceId?'source-copy':arg?'source-argument-claim':rel?'source-argument-relation':atlasNode&&t.hasAttribute('data-atlas-source-line')?'source-atlas-participant':atlasPredicate&&t.hasAttribute('data-atlas-source-line')?'source-atlas-predicate':atlasMatrix?'source-atlas-relation-code':'generated-visual-navigation';
   const rect=[Math.max(0,Math.floor((b.x-v.x)*sx)),Math.max(0,Math.floor((b.y-v.y)*sy)),Math.min(base.w,Math.ceil((b.x+b.width-v.x)*sx)),Math.min(base.h,Math.ceil((b.y+b.height-v.y)*sy))];
   const ratios=[];for(let y=rect[1];y<rect[3];y++)for(let x=rect[0];x<rect[2];x++){const i=(y*base.w+x)*4,p=base.p,q=without.p;const delta=Math.hypot(p[i]-q[i],p[i+1]-q[i+1],p[i+2]-q[i+2]);if(delta<22)continue;ratios.push(contrast(lum(p[i],p[i+1],p[i+2]),lum(q[i],q[i+1],q[i+2])));}
   ratios.sort((a,b)=>a-b);const area=Math.max(1,(rect[2]-rect[0])*(rect[3]-rect[1])),px=ratios.length,upper=ratios[Math.floor((px-1)*.80)]??null,size=Number(t.getAttribute('font-size'))||0;
   const row={sourceId,sourceKind,sourceBriefingClaimId:briefing?.dataset.briefingClaim??null,sourceQuantitativeObservationId:quant?.dataset.quantitativeObservation??null,sourceArgumentClaimId:arg?.dataset.argumentClaimId??null,sourceArgumentRelationId:rel?.dataset.argumentRelationId??null,sourceAtlasParticipantId:atlasNode?.dataset.atlasNode??null,sourceAtlasPredicateId:atlasPredicate?.dataset.atlasPredicate??null,sourceAtlasMatrixEdgeId:atlasMatrix?.dataset.atlasMatrixEdge??null,actualRenderedLineIndex:g?Number(t.dataset.sourceLineIndex):null,actualRenderedTextBoundingBox:[b.x,b.y,b.width,b.height],actualMeasuredPaintDeltaPixels:px,actualPaintedTextAreaFraction:px/area,actualUpperPaintedContrastRatio:upper,actualRasterTextSize:size*sy,actualPaintPresence:px>=Math.max(1,Math.floor(area*.008)),measuredLowContrast:upper!==null&&upper<3.0,measuredSmallRasterText:size*sy<8.5,actualHumanReadabilityEstablished:false};
   rows.push(row);totalPainted+=px;
   if(sourceId){const a=blocks.get(sourceId)||{sourceId,actualMeasuredLines:0,missingPaintLines:0,lowContrastLines:0,smallRasterTextLines:0,minimumRasterTextSize:null,minimumUpperPaintedContrast:null};
    a.actualMeasuredLines++;if(!row.actualPaintPresence)a.missingPaintLines++;if(row.measuredLowContrast)a.lowContrastLines++;if(row.measuredSmallRasterText)a.smallRasterTextLines++;
    a.minimumRasterTextSize=Math.min(a.minimumRasterTextSize??Infinity,row.actualRasterTextSize);
    if(upper!==null)a.minimumUpperPaintedContrast=Math.min(a.minimumUpperPaintedContrast??Infinity,upper);blocks.set(sourceId,a);
   }
  }
  // Score only painted source-bearing lines. Do not rank universal taste or
  // confuse physical display size with the sampled local raster.
  const contextRows=rows.filter(v=>v.sourceKind==='generated-source-context-navigation'),sourceRows=rows.filter(v=>!v.sourceKind.startsWith('generated-')),missing=sourceRows.filter(v=>!v.actualPaintPresence),weak=sourceRows.filter(v=>v.measuredLowContrast),small=sourceRows.filter(v=>v.measuredSmallRasterText);
  const weightedLoss=sourceRows.reduce((s,v)=>s+(!v.actualPaintPresence?6:0)+(v.measuredLowContrast?Math.max(0,3-(v.actualUpperPaintedContrastRatio||0)):0)+Math.max(0,8.5-v.actualRasterTextSize)*.12,0)/Math.max(1,sourceRows.length);
  return{page:index+1,rasterExtent:[base.w,base.h],actualSemanticTextLines:sourceRows.length,actualSourceContextNavigationPaintEvidence:contextRows,actualTotalTextPaintPixels:totalPainted,actualMissingSourcePaintLines:missing,actualLowContrastSourceLines:weak,actualSmallSampleTextLines:small,actualSourceBlockPaintEvidence:[...blocks.values()],actualSampledPaintLoss:weightedLoss,localSamplingNotHumanReadabilityQualification:true};
 }
 // Quantitative figure marks are checked by a second raster without the
 // authored graphical primitives, independently of their numeric attributes.
 async function quantitativeMarkEvidence(svg,base){const marks=[...svg.querySelectorAll('[data-quantitative-mark]')];if(!marks.length)return[];const clone=svg.cloneNode(true);for(const n of clone.querySelectorAll('[data-quantitative-mark]'))n.remove();const omitted=await raster(clone,base.w),vb=svg.viewBox.baseVal,sx=base.w/vb.width,sy=base.h/vb.height,out=[];
  for(const n of marks){const at=k=>Number(n.getAttribute(k)),circle=n.localName==='circle',x=circle?at('cx')-at('r'):at('x'),y=circle?at('cy')-at('r'):at('y'),w=circle?at('r')*2:at('width'),h=circle?at('r')*2:at('height'),bounds=[Math.max(0,Math.floor((x-vb.x)*sx)-1),Math.max(0,Math.floor((y-vb.y)*sy)-1),Math.min(base.w,Math.ceil((x+w-vb.x)*sx)+1),Math.min(base.h,Math.ceil((y+h-vb.y)*sy)+1)];let changed=0;for(let yy=bounds[1];yy<bounds[3];yy++)for(let xx=bounds[0];xx<bounds[2];xx++){const i=(yy*base.w+xx)*4;if(Math.hypot(base.p[i]-omitted.p[i],base.p[i+1]-omitted.p[i+1],base.p[i+2]-omitted.p[i+2])>12)changed++;}out.push({observationId:n.getAttribute('data-quantitative-mark'),actualChangedPaintPixels:changed,actualMarkPaintPresent:changed>0,zeroOrSubpixelMark:w*sx<1,rasterBounds:bounds});}return out;
 }
 async function measure(svgs,{limit=6,retainCanvases=true,priorityPages=[]}={}){
  const indexes=selection(svgs,limit,priorityPages),pages=[],canvases=[];
  for(const i of indexes){const svg=svgs[i],base=await raster(svg),clone=svg.cloneNode(true);for(const t of clone.querySelectorAll('text'))t.remove();const omit=await raster(clone,base.w);const measured=pagePixelEvidence(svg,base,omit,i);measured.actualQuantitativeMarkEvidence=await quantitativeMarkEvidence(svg,base);pages.push(measured);if(retainCanvases)canvases.push({page:i+1,canvas:base.canvas});}
  const reviewed=new Set(indexes),unreviewed=svgs.map((_,i)=>i).filter(i=>!reviewed.has(i)).map(i=>i+1),count=pages.reduce((a,p)=>a+p.actualSemanticTextLines,0);
  const score=pages.reduce((a,p)=>a+p.actualSampledPaintLoss*p.actualSemanticTextLines,0)/Math.max(1,count),missing=pages.reduce((a,p)=>a+p.actualMissingSourcePaintLines.length,0);
  return{report:{schema:'asterion.control.independent-publication-painted-evidence/1',actualSampledPageCount:pages.length,actualTotalPageCount:svgs.length,unreviewedPageNumbers:unreviewed,actualIndependentRasterPageEvidence:pages,actualMeasuredSourceLineCount:count,actualSampledContextNavigationLineCount:pages.reduce((n,p)=>n+p.actualSourceContextNavigationPaintEvidence.length,0),actualMissingSampledContextNavigationLineCount:pages.reduce((n,p)=>n+p.actualSourceContextNavigationPaintEvidence.filter(v=>!v.actualPaintPresence).length,0),actualMissingSourcePaintLineCount:missing,actualQuantitativeMarkCount:pages.reduce((n,p)=>n+p.actualQuantitativeMarkEvidence.length,0),actualMissingQuantitativeMarkCount:pages.reduce((n,p)=>n+p.actualQuantitativeMarkEvidence.filter(v=>!v.actualMarkPaintPresent&&!v.zeroOrSubpixelMark).length,0),actualPaintProxyLoss:score,wholePublicationRasterReviewed:unreviewed.length===0,actualHumanReadabilityOrProfessionalQualityEstablished:false},canvases};
 }
 // An independently observed poor paint block can request more visible
 // typography or a more legible existing palette role. No text is changed,
 // and explicit manual hierarchy choices are not overwritten.
 function correction(report,model,changes){
  const proposals={},counts=new Map(),rows=new Map(model.rows.map(x=>[x.id,x]));
  for(const p of report.actualIndependentRasterPageEvidence||[])for(const b of p.actualSourceBlockPaintEvidence||[]){const old=counts.get(b.sourceId)||{lines:0,missing:0,low:0,small:0};old.lines+=b.actualMeasuredLines;old.missing+=b.missingPaintLines;old.low+=b.lowContrastLines;old.small+=b.smallRasterTextLines;counts.set(b.sourceId,old);}
  const exactPalette=/\b(?:exact|same|identical|preserve|retain|reference)\b[^.!?]{0,40}\b(?:color|colour|palette|pigment|typography|font)\b/i.test(model.brief);
  const explicitCompact=/\b(?:compact|dense|small text|small font)\b/i.test(model.brief);
  for(const[id,a]of counts){const r=rows.get(id);if(!r||changes.priority?.[id]!==undefined||!a.lines)continue;
   const sizeNeed=(a.missing+a.small)/a.lines,contrastNeed=a.low/a.lines;
   if(sizeNeed>.2&&!explicitCompact&&!/\b(?:exact|same|identical|preserve|retain)\b[^.!?]{0,40}\b(?:typography|font|font size)\b/i.test(model.brief))proposals[id]={fontScale:Math.min(1.17,1+sizeNeed*.18),weightBoost:sizeNeed>.5?100:50,actualObservedCause:'insufficient-measured-source-paint-or-small-sampled-type'};
   if(contrastNeed>.2&&!exactPalette&&r.kind==='heading'){(proposals[id]??={}).inkRole='primary';proposals[id].actualObservedContrastEvidence=contrastNeed;}
  }
  return proposals;
 }
 return{measure,correction,raster};
})();
