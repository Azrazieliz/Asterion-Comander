// A source-qualified multi-view visual artifact, not replicated single-page
// illustrations. Derive projection objectives from original concept semantics,
// retain one invented/learned geometry program across all views, and assess
// cross-view consistency independently of each local layout.
const CVArtifact=(()=>{
 const NS='http://www.w3.org/2000/svg',el=(t,a={},v)=>{const n=document.createElementNS(NS,t);for(const[k,x]of Object.entries(a))n.setAttribute(k,String(x));if(v!==undefined)n.textContent=v;return n;},
 words=s=>(s.toLowerCase().match(/[\p{L}\p{N}]+/gu)||[]),clamp=(n,a,b)=>Math.max(a,Math.min(b,n)),
 ctx=document.createElement('canvas').getContext('2d',{willReadFrequently:true});
 const spatial=new Set(['contain','inside','left','right','above','below','behind','front','overlap','larger','smaller','adjacent']),
 functional=new Set(['flow','collect','transform','connect','support','split']);
 const viewKinds=[
  ['overview',/\b(?:overview|whole composition|overall view|system view|ensemble view)\b/i],
  ['detail',/\b(?:detail(?: view)?|close[- ]?up|focused view|focus on)\b/i],
  ['exploded',/\b(?:exploded(?: view)?|separated components|disassembled view)\b/i],
  ['section',/\b(?:cross[- ]section|sectional view|section(?: view)?|interior view|cutaway)\b/i],
  ['flow',/\b(?:flow(?: view| diagram)?|process view|relationship flow|pathway view)\b/i],
  ['comparison',/\b(?:comparison(?: view)?|compare|side.by.side)\b/i],
  ['sequence',/\b(?:sequence(?: view)?|storyboard|ordered views)\b/i],
  ['reference',/\b(?:reference alignment(?: view)?|source[- ]aligned(?: view)?|match (?:the )?original arrangement|prior layout(?: view)?)\b/i]
 ];
 function splitObjective(input){
  const source=input.source.prose,clauses=CVObjective.clauses(source),views=[],masked=source.split('');
  for(const clause of clauses){
   const t=clause.text,command=/^(?:show|include|render|draw|make|provide|create|compare|depict|visualize|visualise|use|add)\b/i.test(t),
    candidate=viewKinds.map(([kind,re])=>({kind,m:t.match(re)})).filter(v=>v.m);
   if(!command||!candidate.length)continue;
   // A view phrase is a projection objective, not another scene concept. If
   // several are named, retain each original phrase and source span.
   candidate.sort((a,b)=>a.m.index-b.m.index);
   for(let i=0;i<candidate.length;i++){
    const {kind,m}=candidate[i],end=candidate[i+1]?.m.index??t.length,target=t.slice(m.index+m[0].length,end).replace(/^\s*(?:of|through|for|on|between|from|the)\s+/i,'').replace(/[,;]\s*(?:and|or)?\s*$/i,'').trim(),
     start=clause.start+m.index,rawEnd=clause.start+end;
    views.push({kind,target,source:{text:source.slice(start,rawEnd),start,end:rawEnd,clauseSpan:[clause.start,clause.end]},origin:'explicit-view-objective',requested:true});
   }
   for(let i=clause.start;i<clause.end;i++)masked[i]=' ';
  }
  return{originalSource:source,conceptProse:masked.join(''),requestedViews:views};
 }
 function matchTargets(target,model){
  const terms=words(target),hits=[];for(const n of model.nodes){const variants=[words(n.label),...n.aliases.map(words)].filter(a=>a.length);if(variants.some(a=>terms.some((_,i)=>a.every((v,j)=>terms[i+j]===v))))hits.push(n.id);}
  return[...new Set(hits)];
 }
 function contained(model,id){return model.relations.filter(r=>r.kind==='contain'&&r.a===id||r.kind==='inside'&&r.b===id).map(r=>r.kind==='contain'?r.b:r.a);}
 function neighbors(model,id){return[...new Set(model.relations.filter(r=>r.a===id||r.b===id).map(r=>r.a===id?r.b:r.a))];}
 function degree(model,id){return neighbors(model,id).length;}
 function inferViews(model,requested,changes={}){
  const views=[],unresolved=[],all=model.nodes.map(n=>n.id),focus=[...all].sort((a,b)=>degree(model,b)-degree(model,a)||a.localeCompare(b))[0];
  const title=id=>model.nodes.find(n=>n.id===id)?.label||id;
  function add(kind,ids,source,requested,target=null){
   ids=[...new Set(ids)];if(!ids.length)return;if(views.some(v=>v.kind===kind&&v.ids.join('|')===ids.join('|')))return;const id='view-'+(views.length+1),name=kind==='overview'?'Complete visual overview':kind==='detail'?'Detail · '+title(target||ids[0]):kind==='section'?'Symbolic interior · '+title(target||ids[0]):kind==='exploded'?'Separated component view · '+title(target||ids[0]):kind==='comparison'?'Comparable visual forms':kind==='sequence'?'Directed conceptual sequence':kind==='reference'?'Source-constrained layout projection':'Relationship flow';
   views.push({id,kind,ids,title:name,source,requested,target,projectionNotPhysicalGeometry:true,originalGraphRetained:true});
  }
  for(const v of requested){
   const targets=matchTargets(v.target,model);
   if(v.kind==='overview'){add(v.kind,all,v.source,true);continue;}
   if(v.kind==='reference'){
    if(/\bexact|pixel.identical|pixel-perfect\b/i.test(v.target)){unresolved.push({source:v.source,reason:'Exact pixel reconstruction is not established by reviewed visual geometry; only source-relative projection is supported.'});continue;}
    const anchored=model.nodes.filter(n=>n.referenceAnchors?.length===1),selected=targets.length?anchored.filter(n=>targets.includes(n.id)):anchored;
    if(selected.length<2){unresolved.push({source:v.source,reason:'Source-aligned projection requires two or more unambiguous original concept anchors.'});continue;}add(v.kind,selected.map(n=>n.id),v.source,true);continue;
   }
   if(v.kind==='comparison'){
    const selected=targets.length?targets:all.slice(0,3);if(selected.length<2||selected.length>4){unresolved.push({source:v.source,reason:'A comparison requires two to four unambiguous original concepts.'});continue;}add(v.kind,selected,v.source,true);continue;
   }
   if(v.kind==='section'||v.kind==='exploded'||v.kind==='detail'){
    const chosen=targets.length===1?targets[0]:targets.length===0&&v.target.replace(/\s+/g,'')===''?focus:null;
    if(!chosen){unresolved.push({source:v.source,reason:'A focused, sectional or separated view needs one source-bound concept.'});continue;}
    const children=contained(model,chosen);
    if(v.kind==='section'||v.kind==='exploded'){if(!children.length){unresolved.push({source:v.source,reason:'The original concept graph establishes no containment parts for that symbolic section.'});continue;}add(v.kind,[chosen,...children],v.source,true,chosen);}
    else add(v.kind,[chosen,...neighbors(model,chosen).slice(0,2)],v.source,true,chosen);continue;
   }
   const edges=model.relations.filter(r=>functional.has(r.kind)),ids=targets.length?[...new Set(edges.filter(r=>targets.includes(r.a)||targets.includes(r.b)).flatMap(r=>[r.a,r.b]))]:[...new Set(edges.flatMap(r=>[r.a,r.b]))];
   if(!ids.length){unresolved.push({source:v.source,reason:'No functional source relations establish a flow or conceptual ordering.'});continue;}add(v.kind,ids,v.source,true);
  }
  // An overview ensures every original node and relation is represented even
  // when explicit views all focus on only one portion of the source.
  if(!views.some(v=>v.kind==='overview'))add('overview',all,{inferredFrom:'complete original concept/relationship graph'},false);
  if(!requested.length){
   const central=all.find(id=>contained(model,id).length>0);
   if(central){add('section',[central,...contained(model,central)],{inferredFrom:'original containment relations'},false,central);add('exploded',[central,...contained(model,central)],{inferredFrom:'same containment components in a separate symbolic projection'},false,central);}
   const links=model.relations.filter(r=>functional.has(r.kind)),ids=[...new Set(links.flatMap(r=>[r.a,r.b]))];
   if(ids.length>1)add('flow',ids,{inferredFrom:'original functional relation graph'},false);
   if(views.length<2&&all.length>1)add('comparison',all.slice(0,Math.min(3,all.length)),{inferredFrom:'comparable original glyph coordinate programs'},false);
   if(views.length<2)add('detail',[focus,...neighbors(model,focus).slice(0,2)],{inferredFrom:'highest-connected original concept'},false,focus);
  }
  if(views.length>6)throw Error('Use at most six distinct original projection objectives per visual artifact.');
  const order=changes.viewOrder||[],sorted=views.slice().sort((a,b)=>a.kind==='overview'?-1:b.kind==='overview'?1:(order.indexOf(a.id)<0?999:order.indexOf(a.id))-(order.indexOf(b.id)<0?999:order.indexOf(b.id)));
  return{views:sorted,unresolved};
 }
 function project(model,view){
  const ids=new Set(view.ids),nodes=model.nodes.filter(n=>ids.has(n.id)),rels=model.relations.filter(r=>ids.has(r.a)&&ids.has(r.b)),
   originalIds=rels.map(r=>r.id),transformed=[];
  let relations=rels,style={...model.p,labels:model.p.labelingExplicit?model.p.labels:true,reserve:model.p.reserve};
  if(view.kind==='exploded'){
   // Separation of previously nested glyphs is an explicit symbolic
   // projection, not evidence that the underlying real system has separated.
   relations=rels.filter(r=>!['contain','inside'].includes(r.kind));
   for(const r of rels.filter(r=>['contain','inside'].includes(r.kind))){
    transformed.push({originalRelation:r.id,operator:'separate-retained-programs',originalKind:r.kind,physicalSeparationEstablished:false});
    relations.push({...r,kind:'connect',conditional:true,origin:'view-projection',originalPredicate:'Original nested relationship (shown separately)'});
   }
   const axis=style.orientation==='portrait'?'above':'left',ordered=[view.target,...view.ids.filter(id=>id!==view.target)];
   for(let i=1;i<ordered.length;i++)relations.push({id:view.id+'-guide-'+i,a:ordered[i-1],b:ordered[i],kind:axis,origin:'view-projection',originalPredicate:'separated-view arrangement convention',conditional:false,source:null});
  }
  if(view.kind==='reference'){
   const prior=/\b(?:prior|memory)\b/i.test(view.source?.text||''),transfers=model.conditionalSourceLayoutTransfers||[],position=[];
   for(const node of nodes){const anchor=node.referenceAnchors[0],actual=anchor.normalizedSourceBounds,raster=anchor.originalWitness?.actualOriginalRasterSha256;
    const matches=prior?transfers.filter(t=>{const r=t.conditionalGeometryTransferReceipt;return t.actualDesignEditOrExecutionAuthorized===false&&t.sourceRoot===anchor.sourceRoot&&r?.actualCurrentOriginalRasterSha256===raster&&Array.isArray(r.actualCurrentNormalizedBox)&&r.actualCurrentNormalizedBox.every((v,i)=>Math.abs(v-actual[i])<.0001)&&Array.isArray(r.conditionalProjectedReferenceNormalizedBox);}):[];
    if(matches.length>1)throw Error('Multiple prior reference geometry projections match one concept; no unique layout change is inferred.');
    const receipt=matches[0]?.conditionalGeometryTransferReceipt;position.push({id:node.id,group:anchor.sourceGroup,sourceRoot:anchor.sourceRoot,anchorId:anchor.id,sourceFactIds:anchor.sourceFactIds,box:receipt?.conditionalProjectedReferenceNormalizedBox||actual,originalActualBox:actual,conditionalPriorTransfer:receipt||null});
   }
   let count=0;
   for(let i=0;i<position.length;i++)for(let j=i+1;j<position.length;j++){const a=position[i],b=position[j];if(a.group!==b.group)continue;const x=a.box,y=b.box;
    const add=(from,to,kind)=>{relations=[...relations,{id:view.id+'-source-'+(++count),a:from.id,b:to.id,kind,origin:'view-projection',originalPredicate:'source-relative '+kind+' design constraint',conditional:true,source:{fromSourceNode:from.anchorId,toSourceNode:to.anchorId,fromBox:from.box,toBox:to.box,sourceFactIds:[...from.sourceFactIds,...to.sourceFactIds],priorTransferNotObservedCurrent:!!from.conditionalPriorTransfer||!!to.conditionalPriorTransfer}}];};
    if(x[2]+.01<=y[0])add(a,b,'left');else if(y[2]+.01<=x[0])add(b,a,'left');
    if(x[3]+.01<=y[1])add(a,b,'above');else if(y[3]+.01<=x[1])add(b,a,'above');
   }
   if(!count)throw Error('The selected source boxes did not establish a distinct shared-coordinate arrangement constraint.');
   transformed.push({operator:'source-relative-layout-projection',actualCurrentAnchorPositions:position,derivedConstraintCount:count,conditionalPriorGeometryNotObservedCurrent:true,pixelReconstructionEstablished:false});
  }
  if(view.kind==='detail'){
   // The focus view retains original geometry; emphasis is through a smaller
   // projected neighborhood and explicit title, not a fictional size change.
   transformed.push({operator:'bounded-neighborhood-projection',focusConcept:view.target,originalProgramScaleUnchanged:true});
  }
  if(view.kind==='section')transformed.push({operator:'retain-measured-aperture-and-contained-programs',focusConcept:view.target,physicalCrossSectionEstablished:false});
  if(view.kind==='flow'||view.kind==='sequence')transformed.push({operator:'project-original-functional-relations',actualChronologyEstablished:false,causalDependencyEstablished:false,cyclePossible:true});
  return{viewModel:{...model,nodes,relations,p:style,title:view.title},semantics:{viewId:view.id,viewKind:view.kind,originalRelationIds:originalIds,originalConceptIds:view.ids,viewSource:view.source,requestedByObjective:view.requested,transformedRelationships:transformed,omittedFromThisView:model.relations.filter(r=>!originalIds.includes(r.id)).map(r=>r.id),fullOriginalGraphRetainedElsewhere:true,worldTruthEstablished:false}};
 }
 function wrap(text,max,size,weight=500){ctx.font=weight+' '+size+'px sans-serif';const lines=[];let current='';for(const tok of text.split(/\s+/)){if(!tok)continue;if(ctx.measureText(tok).width>max){if(current){lines.push(current);current='';}for(const ch of tok){if(current&&ctx.measureText(current+ch).width>max){lines.push(current);current='';}current+=ch;}continue;}if(current&&ctx.measureText(current+' '+tok).width>max){lines.push(current);current=tok;}else current=current?current+' '+tok:tok;}if(current)lines.push(current);return lines;}
 function inkFor(bg){const vals=[1,3,5].map(i=>parseInt(bg.slice(i,i+2),16));return vals.reduce((s,n,i)=>s+n*[.2126,.7152,.0722][i],0)>132?'#20343a':'#e6f4f0';}
 async function comparison(prepared,view,stage,{width,background}){
  const m=prepared.model,nodes=view.ids.map(id=>m.nodes.find(n=>n.id===id)),n=nodes.length,w=clamp(Math.round(width),280,1344),cols=w<500?Math.min(2,n):n,rows=Math.ceil(n/cols),
   margin=Math.max(16,w*.045),gap=Math.max(10,w*.022),cw=(w-2*margin-(cols-1)*gap)/cols,cell=Math.max(95,cw-16),scale=cell/192,labelSize=Math.max(12,w*.019),rowH=cell+labelSize*4,
   height=Math.ceil(margin*2+rows*rowH+labelSize*2),ink=inkFor(background),svg=el('svg',{xmlns:NS,width:w,height,viewBox:'0 0 '+w+' '+height,role:'img','aria-label':view.title});
  svg.append(el('title',{},view.title),el('desc',{},'Comparison at one common normalized source-program coordinate scale; not physical size.'),el('rect',{width:w,height,fill:background}));
  if(!m.p.labelingExplicit||m.p.labels)svg.append(el('text',{x:margin,y:margin*.8,'font-size':labelSize,'font-weight':620,'font-family':'sans-serif',fill:ink},'Shared normalized glyph coordinate scale'));
  const programs=[],masks=[];
  for(let i=0;i<n;i++){
   const node=nodes[i],asset=prepared.constructed.find(v=>v.program.id===node.id),a=await CVVocabulary.acquire(asset.asset),cx=margin+(i%cols)*(cw+gap)+cw/2,cy=margin+labelSize*1.6+Math.floor(i/cols)*rowH+cell/2;
   const lx=cx-96*scale,ly=cy-96*scale,g=el('g',{'data-concept':node.id,'data-program-sha256':prepared.programPins[node.id],'aria-label':node.label,transform:'matrix('+[scale,0,0,scale,lx,ly].join(' ')+')'});
   g.append(el('title',{},node.label));for(const reg of a.regions)g.append(el('path',{d:reg.d,fill:reg.fill,'fill-rule':'evenodd'}));svg.append(g);
   const cv=document.createElement('canvas');cv.width=cv.height=192;const c=cv.getContext('2d',{willReadFrequently:true});c.fill(a.path,'evenodd');const p=c.getImageData(0,0,192,192).data;
   let area=0,minX=192,minY=192,maxX=0,maxY=0;for(let j=0;j<192*192;j++)if(p[j*4+3]>100){area++;const x=j%192,y=(j-x)/192;minX=Math.min(minX,x);minY=Math.min(minY,y);maxX=Math.max(maxX,x+1);maxY=Math.max(maxY,y+1);}
   masks.push({id:node.id,actualOriginalProgramMaskArea:area,actualProgramBounds:[minX,minY,maxX,maxY],commonTransformScale:scale,sourceProgramPin:prepared.programPins[node.id]});
   svg.append(el('line',{x1:cx-cell*.33,x2:cx+cell*.33,y1:cy+cell*.48,y2:cy+cell*.48,stroke:ink,'stroke-width':.9,'stroke-opacity':.55}));
   let y=cy+cell*.5+labelSize*1.25;for(const line of (!m.p.labelingExplicit||m.p.labels?wrap(node.label,cw,labelSize,650):[])){svg.append(el('text',{x:cx,y,'text-anchor':'middle','font-size':labelSize,'font-weight':650,'font-family':'sans-serif',fill:ink,'data-comparison-label':node.id},line));y+=labelSize*1.25;}
   programs.push(asset.program);
  }
  stage.replaceChildren(svg);
  const clipped=[],overlaps=[],boxes=[];for(const t of svg.querySelectorAll('text')){const b=t.getBBox();if(b.x<0||b.y<0||b.x+b.width>w||b.y+b.height>height)clipped.push(t.textContent);for(const a of boxes)if(Math.min(a.x+a.width,b.x+b.width)-Math.max(a.x,b.x)>.7&&Math.min(a.y+a.height,b.y+b.height)-Math.max(a.y,b.y)>.7)overlaps.push(t.textContent);boxes.push(b);}
  const common=masks.every(v=>v.commonTransformScale===scale&&v.actualOriginalProgramMaskArea>0);
  return{svg,report:{kind:'same-coordinate-form-comparison',retainedProgramPins:Object.fromEntries(view.ids.map(id=>[id,prepared.programPins[id]])),generatedGeometryPrograms:programs,
   actualComparisonRasterMasks:masks,commonNormalizedProgramScaleEstablished:common,originalWorldScaleEstablished:false,actualLabelBounds:{clipped,overlaps},actualSvgBoundsObserved:true,
   passMeasuredConstraints:common&&!clipped.length&&!overlaps.length,professionalQualityEstablished:false,sourceWorldTruthEstablished:false,externalEffectsAuthorized:false}};
 }
 async function digest(text){return[...new Uint8Array(await crypto.subtle.digest('SHA-256',new TextEncoder().encode(text)))].map(v=>v.toString(16).padStart(2,'0')).join('');}
 function svgText(svg){return new XMLSerializer().serializeToString(svg);}
 function prefixSvg(svg,prefix){const clone=svg.cloneNode(true),map=new Map();for(const n of clone.querySelectorAll('[id]')){const old=n.id;map.set(old,prefix+old);n.id=prefix+old;}
  for(const n of clone.querySelectorAll('*'))for(const a of [...n.attributes]){let value=a.value;for(const[old,id]of map)value=value.replaceAll('url(#'+old+')','url(#'+id+')').replaceAll('#'+old+' ','#'+id+' ');if(value!==a.value)n.setAttribute(a.name,value);}return clone;}
 function atlas(pages,background){
  const W=1000,margin=35,gap=20,ink=inkFor(background),views=[],svg=el('svg',{xmlns:NS,width:W,role:'img','aria-label':'Complete visual artifact atlas'});let y=margin;
  svg.append(el('title',{},'Complete visual artifact atlas'),el('rect',{width:W,fill:background,'data-atlas-bg':'true'}));
  for(const page of pages){const s=page.svg,box=s.viewBox.baseVal,f=(W-margin*2)/box.width,h=box.height*f;
   svg.append(el('text',{x:margin,y:y+23,'font-family':'sans-serif','font-size':23,'font-weight':650,fill:ink},page.spec.title));y+=38;
   const inner=prefixSvg(s,page.spec.id+'-');inner.setAttribute('x',margin);inner.setAttribute('y',y);inner.setAttribute('width',W-margin*2);inner.setAttribute('height',h);svg.append(inner);views.push({id:page.spec.id,atlasPosition:[margin,y,W-margin*2,h]});y+=h+gap+margin;}
  svg.setAttribute('height',y);svg.setAttribute('viewBox','0 0 '+W+' '+y);svg.querySelector('[data-atlas-bg]').setAttribute('height',y);return{svg,views};
 }
 // Minimal ZIP store writer: no external libraries, services or executable
 // author data. Each file has an independent CRC and native-style SHA pin.
 const crcTable=Uint32Array.from({length:256},(_,i)=>{let c=i;for(let k=0;k<8;k++)c=(c&1?0xedb88320^(c>>>1):c>>>1);return c>>>0;});
 function crc32(bytes){let c=0xffffffff;for(const b of bytes)c=crcTable[(c^b)&255]^(c>>>8);return(c^0xffffffff)>>>0;}
 function zip(files){const enc=new TextEncoder(),chunks=[],central=[];let size=0,centralSize=0;
  const bytes=(n,write)=>{const b=new Uint8Array(n),v=new DataView(b.buffer);write(v);return b;},u16=(v,a,b)=>v.setUint16(a,b,true),u32=(v,a,b)=>v.setUint32(a,b,true);
  for(const file of files){if(!/^[a-zA-Z0-9_.-]+$/.test(file.name))throw Error('Invalid artifact export path.');const name=enc.encode(file.name),data=enc.encode(file.text),crc=crc32(data);
   const local=bytes(30,v=>{u32(v,0,0x04034b50);u16(v,4,20);u16(v,6,0x800);u32(v,14,crc);u32(v,18,data.length);u32(v,22,data.length);u16(v,26,name.length);});
   const header=bytes(46,v=>{u32(v,0,0x02014b50);u16(v,4,20);u16(v,6,20);u16(v,8,0x800);u32(v,16,crc);u32(v,20,data.length);u32(v,24,data.length);u16(v,28,name.length);u32(v,42,size);});central.push(header,name);centralSize+=header.length+name.length;chunks.push(local,name,data);size+=local.length+name.length+data.length;
  }
  const end=bytes(22,v=>{u32(v,0,0x06054b50);u16(v,8,files.length);u16(v,10,files.length);u32(v,12,centralSize);u32(v,16,size);});return new Blob([...chunks,...central,end],{type:'application/zip'});
 }
 async function compose(input,stage,{width,changes={},learnedVocabulary=null,sourceFilesObservedThisOpen=false,retainedPreparation=null}={}){
  const parsed=splitObjective(input);const projected={...input,source:{...input.source,prose:parsed.conceptProse}};
  const prepared=retainedPreparation||await CVConceptual.prepare(projected,{changes,learnedVocabulary,sourceFilesObservedThisOpen}),plan=inferViews(prepared.model,parsed.requestedViews,changes);
  if(plan.unresolved.length)throw Error('Unresolved multi-view objective: '+plan.unresolved.map(v=>v.reason+' ('+v.source.text+')').join(' · '));
  const pages=[],w=clamp(Math.round(width),280,1200);let background=null,backgroundMinimum=null;
  for(const view of plan.views){
   const target=document.createElement('section');target.style.width=w+'px';stage.append(target);
   let rendered,semantics;
   if(view.kind==='comparison'){
    semantics={viewId:view.id,viewKind:view.kind,originalConceptIds:view.ids,originalRelationIds:[],comparisonAtCommonNormalizedProgramScale:true,originalPhysicalScaleEstablished:false,viewSource:view.source,fullOriginalGraphRetainedElsewhere:true};
    rendered=await comparison(prepared,view,target,{width:w,background:background||'#172129'});
   }else{
    const p=project(prepared.model,view);semantics=p.semantics;
    rendered=await CVConceptual.renderPrepared(prepared,target,{width:w,viewModel:p.viewModel,viewSemantics:semantics,layoutRestarts:2,layoutTurns:13,fixedBackground:background,fixedBackgroundMinimum:backgroundMinimum});
   }
   if(!background){const ground=rendered.report.actualRasterSceneEvidence?.groundAgainstActualPigments;background=ground?.hex||'#172129';backgroundMinimum=ground?.minimumPigmentChannelSeparation??null;}
   const svg=rendered.svg,pin=await digest(svgText(svg));pages.push({spec:view,svg,report:rendered.report,semantics,sha256:pin,target,background:svg.querySelector(':scope > rect')?.getAttribute('fill')});
  }
  const covered=new Set(pages.flatMap(p=>p.spec.ids)),relationIds=new Set(pages.flatMap(p=>p.semantics.originalRelationIds)),missingNodes=prepared.model.nodes.filter(n=>!covered.has(n.id)).map(n=>n.id),missingRelations=prepared.model.relations.filter(r=>!relationIds.has(r.id)).map(r=>r.id),
   consistentPrograms=pages.every(p=>p.spec.ids.every(id=>p.report.retainedProgramPins[id]===prepared.programPins[id])),
   consistentBackground=pages.every(p=>p.background===background),allMeasured=pages.every(p=>p.report.passMeasuredConstraints),atlasResult=atlas(pages,background);
  const manifest={schema:'asterion.control.source-bound-multiview-visual-artifact/1',originalObjective:input.brief,originalConceptAndViewProse:input.source.prose,originalViewRequests:parsed.requestedViews,
   originalConceptGraph:{nodes:prepared.model.nodes.map(n=>({id:n.id,label:n.label,descriptions:n.descriptions,meaning:n.meaning,referenceAnchors:n.referenceAnchors.map(a=>a.id)})),relations:prepared.model.relations},
   retainedProgramPins:prepared.programPins,generatedPrograms:prepared.constructed.map(v=>v.program),originalStyleObjective:prepared.model.p,authorDecisionEvidence:prepared.model.authorEvidence,appliedAuthorDefaults:prepared.model.appliedAuthorOrders,
   learnedModelDigest:learnedVocabulary?.digest||null,learnedGeometryProgramCount:prepared.learnedCount,sourceFilesObservedThisOpen,sourceReferenceRoots:prepared.model.referenceRoots,conditionalSourceLayoutTransfers:prepared.model.conditionalSourceLayoutTransfers,
   views:pages.map(p=>({id:p.spec.id,title:p.spec.title,kind:p.spec.kind,projection:p.semantics,svgSha256:p.sha256,actualGeometryEvidence:p.report,background:p.background})),
   crossViewAssessment:{allSourceConceptsRepresented:!missingNodes.length,missingNodes,allOriginalRelationsRepresented:!missingRelations.length,missingRelations,exactProgramPinsConsistent:consistentPrograms,backgroundConsistent:consistentBackground,allViewsPassMeasuredConstraints:allMeasured,physicalCrossSectionOrChronologyEstablished:false},
   atlasLayout:atlasResult.views,printPagePolicy:{format:prepared.model.p.orientation==='portrait'?'A4 portrait':'A4 landscape',vectorViewsPreserved:true,oneViewPerPrintPage:true,actualPrinterOutputVerified:false},
   sourceGraphModified:false,originalWorldTruthEstablished:false,professionalQualityEstablished:false,editablePrograms:true,externalEffectsAuthorized:false,passMeasuredConstraints:allMeasured&&consistentPrograms&&consistentBackground&&!missingNodes.length&&!missingRelations.length};
  // A complete set is held together under one manifest and program pin graph.
  return{pages,atlas:atlasResult.svg,manifest,prepared};
 }
 return{splitObjective,inferViews,project,compose,zip,svgText};
})();
