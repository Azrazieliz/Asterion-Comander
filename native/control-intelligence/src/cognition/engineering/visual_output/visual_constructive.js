// Construct unfamiliar visual forms from a compositional geometry objective, not named-object
// templates. Candidate Boolean structure is checked against actual raster topology.
const CVConstruct=(()=>{
 const words=s=>s.toLowerCase(),P=192,TAU=Math.PI*2;
 // A current raster needs distinct foreground/void neighborhoods. This
 // is a renderer resource extent, not the intelligence quantity domain.
 const geometryCapacity=()=>Math.floor(P*P/64);
 const TYPES=[['rounded rectangle',/\brounded\s+rectang(?:le|ular)\b/i],['capsule',/\bcapsule[s]?\b/i],['ellipse',/\b(?:ellipse[s]?|oval[s]?|elliptical)\b/i],['disk',/\b(?:disk[s]?|disc[s]?|circle[s]?|circular)\b/i],['rectangle',/\b(?:rectangle[s]?|rectangular|square[s]?)\b/i],['triangle',/\b(?:triangle[s]?|triangular)\b/i],['diamond',/\b(?:diamond[s]?|rhombus)\b/i],['star',/\b(?:star[s]?|star-shaped)\b/i],['polygon',/\b(?:polygon[s]?|hexagon[s]?|hexagonal)\b/i],['ring',/\b(?:ring[s]?|annular)\b/i],['crescent',/\b(?:crescent[s]?)\b/i],['teardrop',/\b(?:teardrop[s]?)\b/i]];
 const COLORS={'copper':'#b26f48','ochre':'#b18b4e','gold':'#ba9443','silver':'#babfc5','teal':'#267d78','turquoise':'#2c9996','blue':'#385f83','navy':'#24394d','purple':'#69486d','violet':'#7564a0','green':'#507455','red':'#ae4144','coral':'#bc6b60','black':'#24282c','cream':'#e3d8b8','white':'#f1f0eb','rose':'#ae7888','orange':'#be7440','grey':'#6c7377','gray':'#6c7377'};
 const kind=s=>TYPES.find(([,p])=>p.test(s))?.[0]||null;
 const featureWord=/\b(hole[s]?|cutout[s]?|opening[s]?|aperture[s]?|slot[s]?|hollow[s]?|void[s]?|notch(?:es)?|cut away|tab[s]?|fin[s]?|spoke[s]?|petal[s]?|rib[s]?|appendage[s]?|attachment[s]?|attached)\b/i;
 function descriptor(part,negative){
  const l=words(part.text),f=l.match(featureWord);if(!f)return{unresolved:'Feature operation not established'};
  const term=f[0],open=/^notch/.test(term)||/\b(open[- ]edge|edge cutout|edge opening)\b/.test(l),subtract=/^(hole|cutout|opening|aperture|slot|hollow|void|cut away|notch)/.test(term);
  const operation=subtract?(open?'subtract-open':'subtract'):'union';
  // A hole or attachment is a broad selector; a tab/fin/slot is a more
  // specific intended role. A role is not a claim of visual recognition.
  const role=/^slot/.test(term)?'slot':subtract?null:/^(appendage|attachment|attached)/.test(term)?null:term.replace(/s$/,'');
  const shape=kind(l)||(role==='slot'?'capsule':null),place=/\b(row|linear|across|line of|horizontal)\b/.test(l)?'linear':
    /\b(vertical|column)\b/.test(l)?'vertical':/\b(radial(?:ly)?|around|circumferential)\b/.test(l)?'radial':
    /\b(center(?:ed|al)?|centre(?:d|al)?)\b/.test(l)?'center':open?'offset':null;
  const quantity=CVObjective.quantity(l.slice(0,f.index),{negatedScope:negative,plural:/s$|ches$/.test(term),max:geometryCapacity()});
  if(quantity.unresolved)return{unresolved:quantity.unresolved};
  if(/\b(?:additional|extra|other than|either|except|unless|neither|nor)\b/.test(l))return{unresolved:'The feature scope refers to an additional, exceptional or alternative group that is not identified'};
  const residual=l.slice(0,f.index)+l.slice(f.index+term.length);
  const negativeModifier=residual.replace(/\b(?:no more than|not more than|no fewer than|not fewer than|not any)\b/g,'').replace(/\b(?:no|none|zero)\b/g,'');
  if(/\b(?:not|without|avoid|exclude|except|unless)\b/.test(negativeModifier))return{unresolved:'A negated feature modifier is not a cardinality requirement'};
  return{selector:{operation,role,kind:shape,placement:place},quantity:{...quantity,sourceSpan:quantity.localSpan?[part.start+quantity.localSpan[0],part.start+quantity.localSpan[1]]:null},source:part,origin:'explicit-objective-constraint'};
 }
 function variableDomain(requirements,capacity=geometryCapacity()){
  const ops=['subtract','subtract-open','union'],vs=[];
  for(const operation of ops){
   const rs=requirements.filter(r=>r.selector.operation===operation&&r.quantity.max>0);if(!rs.length)continue;
   const selectors=rs.map(r=>r.selector),kinds=new Set(selectors.map(s=>s.kind).filter(Boolean)),roles=new Set(selectors.map(s=>s.role).filter(Boolean)),
    positiveUnspecifiedShape=rs.some(r=>r.quantity.min>0&&!r.selector.kind),positiveUnspecifiedRole=rs.some(r=>r.quantity.min>0&&!r.selector.role);
   if(positiveUnspecifiedShape||!kinds.size){for(const v of operation==='union'?['rectangle','triangle','ellipse']:['disk','diamond','rectangle'])kinds.add(v);}
   if(positiveUnspecifiedRole||!roles.size)roles.add(operation==='union'?'attachment':operation==='subtract-open'?'notch':'hole');
   const placements=operation==='subtract-open'?['offset']:['center','radial','linear','vertical'];
   for(const role of roles)for(const kind of kinds)for(const placement of placements){
    const v={operation,role,kind,placement,max:placement==='center'||placement==='offset'?1:capacity};
    if(!rs.some(r=>r.quantity.min>0&&CVObjective.matches(r.selector,v)))continue;
    const explicit=rs.some(r=>r.quantity.min>0&&r.selector.kind===kind),roleExplicit=rs.some(r=>r.quantity.min>0&&r.selector.role===role),
     placeExplicit=rs.some(r=>r.quantity.min>0&&r.selector.placement===placement);
    const defaultKind=operation==='union'?'rectangle':'disk';
    const preferredPlace=operation==='subtract-open'?'offset':rs.some(r=>r.quantity.min>1&&CVObjective.matches(r.selector,v))?'radial':'center';
    v.cost=1+(explicit?0:kind===defaultKind?.02:.14)+(roleExplicit?0:.03)+(placeExplicit?0:placement===preferredPlace?.01:.08);
    vs.push(v);
   }
  }return vs;
 }
 function parse(brief,body){
  const clauses=CVObjective.clauses(body),forms=[],relations=[],unknown=[];if(clauses.length>48)throw Error('Use a bounded geometry brief.');
  for(const clause of clauses){const sentence=clause.text,m=sentence.match(/^(?:make|create|construct|form|build|draw)\s+"([^"]+)"\s+(?:from|as|with)\s+(.+)$/i)||sentence.match(/^"([^"]+)"\s+is\s+(.+)$/i);
   if(!m){relations.push(clause);continue;}
   const name=m[1].trim(),source=m[2],start=clause.end-source.length,parts=CVObjective.featureSegments(body,start,clause.end);
   if(!name||name.length>60||forms.some(f=>f.name.toLowerCase()===name.toLowerCase())||!parts.length)throw Error('Each constructed form needs one distinct quoted name.');
   const primary=words(parts[0].text),base=kind(primary);if(!base)throw Error('A base shape is not grounded for '+name+'. Describe its geometry.');
   const aspect=/\b(tall|vertical|slender|upright)\b/.test(primary)?.65:/\b(wide|horizontal|broad|landscape)\b/.test(primary)?1.5:1;
   let color=Object.keys(COLORS).find(k=>new RegExp('\\b'+k+'\\b').test(primary));
   if(/\b(no|not|without|except|or)\b/.test(primary)){unknown.push({form:name,clause:parts[0].text,sourceSpan:[parts[0].start,parts[0].end],reason:'Unresolved base-shape or attribute negation'});}
   const obj={name,base,aspect,color:color?COLORS[color]:['#28645f','#a35c49','#606b8c','#9a7b42','#7b4962'][forms.length%5],colorExplicit:!!color,symmetry:/\b(asymmetric|irregular)\b/.test(primary)?'none':'bilateral',holes:[],attachments:[],source:sentence,sourceSpan:[clause.start,clause.end],requirements:[]};
   const intrinsic=(operation,placement)=>({selector:{operation,role:null,kind:'disk',placement},quantity:{min:1,max:1,mode:'intrinsic',explicit:false},source:parts[0],origin:'base-geometry-definition'});
   if(base==='ring')obj.requirements.push(intrinsic('subtract','center'));
   if(base==='crescent')obj.requirements.push(intrinsic('subtract-open','offset'));
   let scope=false,scopeIntroducedBy=null;
   for(const part of parts.slice(1)){
    if(part.connector==='except'){unknown.push({form:name,clause:part.text,sourceSpan:[part.start,part.end],reason:'Exceptional feature scope needs explicit binding'});continue;}
    const raw=descriptor(part,false),explicit=raw.quantity?.explicit===true;
    if(part.connector==='without'){scope=true;scopeIntroducedBy='without';}
    else if(part.connector==='with'||part.connector==='but'){scope=false;scopeIntroducedBy=null;}
    else if(explicit&&raw.quantity.min>0){if(scope&&scopeIntroducedBy==='without'){unknown.push({form:name,clause:part.text,sourceSpan:[part.start,part.end],reason:'Positive count under a shared without-scope needs an explicit with/but boundary'});continue;}scope=false;scopeIntroducedBy=null;}
    if(part.connector==='or'&&!scope&&raw.quantity?.max!==0){unknown.push({form:name,clause:part.text,sourceSpan:[part.start,part.end],reason:'Alternative feature requirements have not been independently resolved'});continue;}
    const r=scope?descriptor(part,true):raw;
    if(r.unresolved){unknown.push({form:name,clause:part.text,sourceSpan:[part.start,part.end],reason:r.unresolved});continue;}
    obj.requirements.push(r);scope=r.quantity.max===0;if(scope&&!scopeIntroducedBy)scopeIntroducedBy='explicit-absence';if(!scope)scopeIntroducedBy=null;
   }
   const capacity=geometryCapacity();const solution=obj.requirements.some(r=>r.quantity.min>capacity)?{state:'search-unresolved',reason:'The requested count exceeds this raster’s current distinguishable-feature allocation.'}:CVObjective.solve(obj.requirements,variableDomain(obj.requirements,capacity),{limit:capacity});
   obj.interpretation={state:solution.state,requirements:solution.requirements||obj.requirements,statesExamined:solution.statesExamined||0,optimalityEstablished:solution.optimalityEstablished===true,conflictSources:solution.conflictSources||[]};
   if(solution.state!=='satisfied'){unknown.push({form:name,clause:sentence,sourceSpan:[clause.start,clause.end],reason:solution.reason});}
   else for(const group of solution.groups){
    const related=obj.requirements.filter(r=>CVObjective.matches(r.selector,group)),feature={n:group.n,kind:group.kind,role:group.role,placement:group.placement,source:related.map(r=>r.source.text).join(' · '),sourceSpans:related.map(r=>[r.source.start,r.source.end])};
    (group.operation==='union'?obj.attachments:obj.holes).push(feature);
   }
   if(obj.holes.reduce((s,v)=>s+v.n,0)>geometryCapacity()||obj.attachments.reduce((s,v)=>s+v.n,0)>geometryCapacity())unknown.push({form:name,clause:sentence,sourceSpan:obj.sourceSpan,reason:'The combined feature count exceeds the current raster distinction allocation'});
   forms.push(obj);if(forms.length>6)throw Error('Use at most six distinct original geometric forms.');
  }
  if(!forms.length)throw Error('Describe at least one new form, for example: Create "Halo" from a disk with six circular holes arranged radially.');
  const relationText=relations.map(r=>r.text).join('. ');if(forms.length>1){let rel;try{rel=CVAssembly.read(relationText,forms);}catch(e){throw Error('The original form relationships remain unresolved: '+e.message);}const matched=rel.constraints.map(c=>c.source.toLowerCase());for(const r of relations)if(!matched.some(v=>r.text.toLowerCase().includes(v)))unknown.push({clause:r.text,sourceSpan:[r.start,r.end],reason:'Unrepresented relation'});}
  else if(relations.length)unknown.push(...relations.map(r=>({clause:r.text,sourceSpan:[r.start,r.end],reason:'Unrepresented relation'})));
  return{forms,relations:relationText,unknown,source:body,requestedSymmetry:forms.map(f=>f.symmetry),objectiveInterpretationEstablished:unknown.length===0};
 }
 function fromNative(input){
  const plan=input.source.nativeConstruction,original=input.source.prose;
  if(plan.schema!=='asterion.control.native-original-constructive-geometry/1'||plan.originalObjective!==original||plan.externalEffectsAuthorized!==false)throw Error('Native original geometry program source changed.');
  const unknown=Array.isArray(plan.unresolved)?plan.unresolved.slice():[],forms=[],names=new Set();
  for(const [index,role] of plan.forms.entries()){
   if(!TYPES.some(([type])=>type===role.base)||names.has(role.name))throw Error('Native original form role is unresolved.');names.add(role.name);
   const excluded=new Set(role.actualOriginalExcludedColorCandidates||[]),nativeColor=role.actualOriginalColorCandidate;const fallback=Object.keys(COLORS).filter(k=>!excluded.has(k));const chosen=nativeColor&&COLORS[nativeColor]&&!excluded.has(nativeColor)?nativeColor:fallback[index%Math.max(1,fallback.length)];if(!chosen)throw Error('The original color constraints leave no available native palette choice.');const form={...role,aspect:role.aspect||1,color:COLORS[chosen],colorExplicit:!!nativeColor,symmetry:role.symmetry==='unresolved'?'none':role.symmetry,holes:[],attachments:[],requirements:role.requirements.slice()};
   // Intrinsic base geometry is a renderer mechanism, not invented owner evidence.
   if(form.base==='ring'||form.base==='crescent')form.requirements.push({selector:{operation:form.base==='ring'?'subtract':'subtract-open',role:null,kind:'disk',placement:form.base==='ring'?'center':'offset'},quantity:{min:1,max:1,mode:'intrinsic',explicit:false},source:{text:role.source,start:role.sourceSpan[0],end:role.sourceSpan[1]},origin:'base-geometry-definition'});
   const capacity=geometryCapacity(),work=Number(plan.actualNativeGeometrySearchWorkGrant);const allocated=Number.isSafeInteger(work)&&work>0?work:20000;
   const invalidCount=form.requirements.some(r=>!Number.isSafeInteger(r.quantity.min)||!Number.isSafeInteger(r.quantity.max)||r.quantity.min>capacity);
   const solution=invalidCount?{state:'search-unresolved',reason:'The requested original count requires a greater exact renderer allocation.'}:CVObjective.solve(form.requirements,variableDomain(form.requirements,capacity),{limit:capacity,states:allocated});
   form.interpretation={state:solution.state,requirements:solution.requirements||form.requirements,statesExamined:solution.statesExamined||0,optimalityEstablished:solution.optimalityEstablished===true,conflictSources:solution.conflictSources||[]};
   if(solution.state!=='satisfied'){unknown.push({form:form.name,clause:role.source,sourceSpan:role.sourceSpan,reason:solution.reason});}
   else for(const group of solution.groups){const related=form.requirements.filter(r=>CVObjective.matches(r.selector,group)),feature={n:group.n,kind:group.kind,role:group.role,placement:group.placement,source:related.map(r=>r.source.text).join(' · '),sourceSpans:related.map(r=>[r.source.start,r.source.end])};(group.operation==='union'?form.attachments:form.holes).push(feature);}
   forms.push(form);
  }
  return{forms,relations:plan.actualExplicitOriginalRelationText||'',unknown,source:original,requestedSymmetry:forms.map(f=>f.symmetry),objectiveInterpretationEstablished:unknown.length===0&&plan.actualCompleteOriginalIntentIndependentlyEstablished===true,nativeOriginalSourceRoleProgram:true};
 }
 function primitive(ctx,type,x,y,w,h,rotation=0){ctx.save();ctx.translate(x,y);ctx.rotate(rotation);ctx.scale(w/2,h/2);ctx.beginPath();
  if(['disk','ellipse','ring','crescent'].includes(type))ctx.ellipse(0,0,1,1,0,0,TAU);
  else if(type==='rounded rectangle'||type==='capsule')ctx.roundRect(-1,-1,2,2,type==='capsule'?.88:.26);
  else if(type==='rectangle')ctx.rect(-1,-1,2,2);
  else if(type==='teardrop'){ctx.moveTo(0,-1);ctx.bezierCurveTo(.12,-.5,1.05,.05,.92,.57);ctx.bezierCurveTo(.84,1.14,-.84,1.14,-.92,.57);ctx.bezierCurveTo(-1.05,.05,-.12,-.5,0,-1);ctx.closePath();}
  else{const n=type==='triangle'?3:type==='diamond'?4:type==='star'?10:6;for(let i=0;i<n;i++){const a=i*TAU/n-Math.PI/2,r=type==='star'&&i%2?.46:1;const xx=Math.cos(a)*r,yy=Math.sin(a)*r;if(!i)ctx.moveTo(xx,yy);else ctx.lineTo(xx,yy);}ctx.closePath();}
  ctx.fill();ctx.restore();
 }
 function topology(im,w,h){const mask=Uint8Array.from({length:w*h},(_,i)=>im[4*i+3]>100?1:0),seen=new Uint8Array(mask.length);let positive=0,holes=0,area=0,voidArea=0,largestHole=0,diff=0,union=0;
 for(let i=0;i<mask.length;i++){if(mask[i])area++;const x=i%w,y=Math.floor(i/w),j=y*w+w-1-x;union+=mask[i]||mask[j];diff+=mask[i]!==mask[j];if(seen[i])continue;const type=mask[i],queue=[i];seen[i]=1;let border=false;
  for(let k=0;k<queue.length;k++){const a=queue[k],x=a%w,y=Math.floor(a/w);if(x===0||x===w-1||y===0||y===h-1)border=true;for(const b of [x>0?a-1:-1,x+1<w?a+1:-1,y>0?a-w:-1,y+1<h?a+w:-1])if(b>=0&&!seen[b]&&mask[b]===type){seen[b]=1;queue.push(b);}}
  if(type)positive++;else if(!border){holes++;voidArea+=queue.length;largestHole=Math.max(largestHole,queue.length);}
 }return{foregroundComponents:positive,enclosedHoles:holes,areaFraction:area/(w*h),enclosedVoidFraction:voidArea/(w*h),largestHolePixels:largestHole,horizontalReflectionMismatch:diff/Math.max(1,union),actualPixelTopologyObserved:true};}
 function positions(g,w,h,rad,phase){const p=[];for(let j=0;j<g.n;j++){if(g.placement==='center'){p.push([96,96,0]);continue;}if(g.placement==='offset'){p.push([96+w*.33,96-h*.11,0]);continue;}
  if(g.placement==='linear'||g.placement==='vertical'){const f=g.n===1?0:(j/(g.n-1)-.5)*rad*1.65;p.push([96+(g.placement==='linear'?w*f:0),96+(g.placement==='vertical'?h*f:0),g.placement==='vertical'?Math.PI/2:0]);continue;}
  const a=j*TAU/g.n+phase-Math.PI/2;p.push([96+Math.cos(a)*w*rad,96+Math.sin(a)*h*rad,a+Math.PI/2]);}return p;}
 function candidate(form,profile){
 const scene=document.createElement('canvas');scene.width=scene.height=P;const g=scene.getContext('2d',{willReadFrequently:true});g.fillStyle=form.color;const max=profile.size,w=max*Math.min(1,form.aspect),h=max*Math.min(1,1/form.aspect);
 primitive(g,form.base,96,96,w,h);let featureReceipts=[];
 for(const a of form.attachments){const p=positions(a,w,h,.44,profile.phase),size=Math.min(w,h)*Math.min(.32,1.1/Math.sqrt(a.n)*profile.tab);for(const [x,y,theta]of p)primitive(g,a.kind,x,y,size,size*(a.kind==='rectangle'?1.5:1),theta);featureReceipts.push({source:a.source,generatedFeatures:a.n,operation:'union'});}
 g.globalCompositeOperation='destination-out';for(let j=0;j<form.holes.length;j++){const a=form.holes[j],n=a.n,rad=a.placement==='center'||a.placement==='offset'?0:profile.rad+j*.045,p=positions(a,w,h,rad,profile.phase),m=Math.min(w,h);
 const size=a.placement==='offset'?m*.85:a.placement==='center'?m*profile.center:m*Math.min(.23,profile.hole/Math.sqrt(Math.max(1,n/2)));for(const [x,y,theta]of p)primitive(g,a.kind,x,y,size*(a.kind==='capsule'?1.65:1),size,theta);featureReceipts.push({source:a.source,generatedFeatures:a.n,operation:'subtract'});}
 g.globalCompositeOperation='source-over';const measured=topology(g.getImageData(0,0,P,P).data,P,P),expectedHoles=form.holes.filter(a=>a.placement!=='offset').reduce((n,a)=>n+a.n,0),sym=form.base==='crescent'||form.symmetry==='none'?0:measured.horizontalReflectionMismatch;
 let loss=6*Math.abs(measured.foregroundComponents-1)+4*Math.abs(measured.enclosedHoles-expectedHoles)+sym*.8+2*Math.max(0,.15-measured.areaFraction)**2+2*Math.max(0,measured.areaFraction-.7)**2;
 if(measured.enclosedHoles&&measured.largestHolePixels<9)loss+=2;
 return{scene,measured,featureReceipts,expectedHoles,loss,qualified:measured.foregroundComponents===1&&measured.enclosedHoles===expectedHoles&&measured.areaFraction>.04&&(form.symmetry==='none'||form.base==='crescent'||sym<.16)};}
 function build(form){if(form.interpretation?.state!=='satisfied')throw Error('Construction requires an established interpretation.');let best=null,attempts=[];for(let j=0;j<18;j++){const profile={size:112+(j%3)*12,phase:j%2?Math.PI/Math.max(2,form.holes[0]?.n||form.attachments[0]?.n||4):0,tab:.55+(j%4)*.11,hole:.12+(j%3)*.035,rad:.27+(Math.floor(j/3)%3)*.045,center:.36+(j%4)*.07},a=candidate(form,profile);attempts.push({parameters:profile,loss:a.loss,measured:a.measured,qualified:a.qualified});
 if(!best||a.qualified&&!best.qualified||a.qualified===best.qualified&&a.loss<best.loss)best={...a,index:j};}
 if(!best.qualified)throw Error(form.name+': no candidate established the requested measured topology. The form was withheld.');return{asset:{name:form.name,png:best.scene.toDataURL('image/png').split(',')[1]},receipt:{name:form.name,sourceClause:form.source,sourceSpan:form.sourceSpan,intendedCardinalityInterpretation:form.interpretation,constructionQualification:{independentEnclosedHoleCountMeasured:true,primitiveProgramsExecuted:true,individualFeatureRoleRecognitionEstablished:false},derivedGeometry:{base:form.base,aspect:form.aspect,holes:form.holes,attachments:form.attachments,colorExplicit:form.colorExplicit},expectedEnclosedHoles:best.expectedHoles,selectedPixelTopology:best.measured,selectedFeatureOperations:best.featureReceipts,selected:best.index,initialLoss:attempts[0].loss,measuredLossReduction:attempts[0].loss-best.loss,attempts}};}
 // The original program and acquired contours survive both responsive layout and an
 // explicit relationship revision. Neither path invokes synthesis a second time.
 function evidence(scene,program,revision){const measured=scene.report;scene.report={...measured,kind:'constructive-original-geometry',geometryObjective:program.spec.source,objectiveInterpretationEstablished:program.spec.objectiveInterpretationEstablished,generatedFormPrograms:program.receipts,composedRelations:measured.requestedRelations,sourceRelationVerification:measured.sourceRelationVerification,actualCanvasMasks:measured.realRasterObservation,selectedLayerOrder:measured.actualLayerOrder,layoutOptimization:{attempts:measured.attempts,initialLoss:measured.initialLoss,measuredLossReduction:measured.measuredLossReduction},observedOriginalImageSupplied:false,allGeometryGeneratedLocally:true,originalFormProgramsReused:!!revision||program.reused===true,semanticRealWorldRecognitionEstablished:false,professionalQualityEstablished:false,externalEffectsAuthorized:false,externalModelUsed:false};scene.session.constructedProgram=program;return scene;}
 async function compose(input,host,options={}){
  const retained=options.prior?.constructedProgram;let program;
  if(retained){if(retained.objective!==input.source.prose)throw Error('The original construction objective changed.');program={...retained,reused:true};}
  else {const spec=input.source.nativeConstruction?fromNative(input):parse(input.brief,input.source.prose);if(spec.unknown.length)throw Error('Unresolved geometry interpretation: '+spec.unknown.map(v=>v.clause+' ('+v.reason+')').join(' · '));const constructed=spec.forms.map(build),data={brief:input.brief+'. '+spec.relations,source:{title:input.source.title||'Original constructed geometry',kind:'source-illustration',assets:constructed.map(a=>a.asset)}};program={objective:input.source.prose,spec,data,receipts:constructed.map(a=>a.receipt),reused:false};}
  const scene=await CVAssembly.compose(program.data,host,{...options,relationText:program.spec.relations});
  return evidence(scene,program,options.revision);
 }
 return{compose,parse,build};
})();
