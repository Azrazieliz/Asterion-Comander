// Construct unfamiliar visual forms from a compositional geometry objective, not named-object
// templates. Candidate Boolean structure is checked against actual raster topology.
const CVConstruct=(()=>{
 const words=s=>s.toLowerCase(),P=192,TAU=Math.PI*2;
 const TYPES=[['rounded rectangle',/\brounded\s+rectang(?:le|ular)\b/i],['capsule',/\bcapsule[s]?\b/i],['ellipse',/\b(?:ellipse[s]?|oval[s]?|elliptical)\b/i],['disk',/\b(?:disk[s]?|disc[s]?|circle[s]?|circular)\b/i],['rectangle',/\b(?:rectangle[s]?|rectangular|square[s]?)\b/i],['triangle',/\b(?:triangle[s]?|triangular)\b/i],['diamond',/\b(?:diamond[s]?|rhombus)\b/i],['star',/\b(?:star[s]?|star-shaped)\b/i],['polygon',/\b(?:polygon[s]?|hexagon[s]?|hexagonal)\b/i],['ring',/\b(?:ring[s]?|annular)\b/i],['crescent',/\b(?:crescent[s]?)\b/i],['teardrop',/\b(?:teardrop[s]?)\b/i]];
 const COLORS={'copper':'#b26f48','ochre':'#b18b4e','gold':'#ba9443','silver':'#babfc5','teal':'#267d78','turquoise':'#2c9996','blue':'#385f83','navy':'#24394d','purple':'#69486d','violet':'#7564a0','green':'#507455','red':'#ae4144','coral':'#bc6b60','black':'#24282c','cream':'#e3d8b8','white':'#f1f0eb','rose':'#ae7888','orange':'#be7440','grey':'#6c7377','gray':'#6c7377'};
 const NUM={a:1,an:1,one:1,two:2,three:3,four:4,five:5,six:6,seven:7,eight:8,nine:9,ten:10,eleven:11,twelve:12},count=s=>NUM[s]||Math.max(1,Math.min(12,+s||1)),kind=s=>TYPES.find(([,p])=>p.test(s))?.[0]||null;
 function parse(brief,body){
  const clauses=body.split(/[.;\n]/).map(s=>s.trim()).filter(Boolean),forms=[],relations=[],unknown=[];if(clauses.length>48)throw Error('Use a bounded geometry brief.');
  for(const sentence of clauses){const m=sentence.match(/^(?:make|create|construct|form|build|draw)\s+"([^"]+)"\s+(?:from|as|with)\s+(.+)$/i)||sentence.match(/^"([^"]+)"\s+is\s+(.+)$/i);
   if(!m){relations.push(sentence);continue;}const name=m[1].trim(),source=m[2],parts=source.split(/\bwith\b|\band\b|,/i).map(s=>s.trim()).filter(Boolean);if(!name||name.length>60||forms.some(f=>f.name.toLowerCase()===name.toLowerCase())||!parts.length)throw Error('Each constructed form needs one distinct quoted name.');
   const base=kind(parts[0]),primary=words(parts[0]);if(!base)throw Error('A base shape is not grounded for '+name+'. Describe its geometry.');
   const aspect=/\b(tall|vertical|slender|upright)\b/.test(primary)?.65:/\b(wide|horizontal|broad|landscape)\b/.test(primary)?1.5:1;
   let color=Object.keys(COLORS).find(k=>new RegExp('\\b'+k+'\\b').test(primary));
   const obj={name,base,aspect,color:color?COLORS[color]:['#28645f','#a35c49','#606b8c','#9a7b42','#7b4962'][forms.length%5],colorExplicit:!!color,symmetry:/\b(asymmetric|irregular)\b/.test(primary)?'none':'bilateral',holes:[],attachments:[],source:sentence};
   if(base==='ring')obj.holes.push({n:1,kind:'disk',placement:'center',source:parts[0]});
   if(base==='crescent')obj.holes.push({n:1,kind:'disk',placement:'offset',source:parts[0]});
   for(const p of parts.slice(1)){const l=words(p),num=l.match(/\b(a|an|one|two|three|four|five|six|seven|eight|nine|ten|eleven|twelve|[0-9]+)\b/);if(num&&/^\d+$/.test(num[1])&&+num[1]>12)throw Error('Repeated feature count exceeds the geometry profile.');const n=num?count(num[1]):1;
    const subtract=/\b(hole[s]?|cutout[s]?|opening[s]?|aperture[s]?|slot[s]?|hollow|void[s]?|cut away)\b/.test(l),attach=/\b(tab[s]?|fin[s]?|spoke[s]?|petal[s]?|rib[s]?|appendage[s]?|attached)\b/.test(l);
    if(!subtract&&!attach){unknown.push({form:name,clause:p});continue;}const t=kind(p)||(l.includes('slot')?'capsule':null);if(!t){unknown.push({form:name,clause:p});continue;}
    const place=/\b(row|linear|across|line of)\b/.test(l)?'linear':/\b(vertical|column)\b/.test(l)?'vertical':n===1?'center':'radial';
    const group={n,kind:t,placement:place,source:p};if(subtract)obj.holes.push(group);else obj.attachments.push(group);
   }
   if(obj.holes.reduce((s,v)=>s+v.n,0)>12||obj.attachments.reduce((s,v)=>s+v.n,0)>12)throw Error('Each form admits at most twelve apertures and twelve attached features.');forms.push(obj);if(forms.length>6)throw Error('Use at most six distinct original geometric forms.');
  }
  if(!forms.length)throw Error('Describe at least one new form, for example: Create "Halo" from a disk with six circular holes arranged radially.');
  const relationText=relations.join('. ');if(forms.length>1){let rel;try{rel=CVAssembly.read(relationText,forms);}catch(e){throw Error('The original form relationships remain unresolved: '+e.message);}const matched=rel.constraints.map(c=>c.source.toLowerCase());for(const r of relations)if(!matched.some(v=>r.toLowerCase().includes(v)))unknown.push({clause:r});}
  else if(relations.length)unknown.push(...relations.map(clause=>({clause})));
  return{forms,relations:relationText,unknown,source:body,requestedSymmetry:forms.map(f=>f.symmetry)};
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
 function build(form){let best=null,attempts=[];for(let j=0;j<18;j++){const profile={size:112+(j%3)*12,phase:j%2?Math.PI/Math.max(2,form.holes[0]?.n||form.attachments[0]?.n||4):0,tab:.55+(j%4)*.11,hole:.12+(j%3)*.035,rad:.27+(Math.floor(j/3)%3)*.045,center:.36+(j%4)*.07},a=candidate(form,profile);attempts.push({parameters:profile,loss:a.loss,measured:a.measured,qualified:a.qualified});
 if(!best||a.qualified&&!best.qualified||a.qualified===best.qualified&&a.loss<best.loss)best={...a,index:j};}
 if(!best.qualified)throw Error(form.name+': no candidate established the requested measured topology. The form was withheld.');return{asset:{name:form.name,png:best.scene.toDataURL('image/png').split(',')[1]},receipt:{name:form.name,sourceClause:form.source,derivedGeometry:{base:form.base,aspect:form.aspect,holes:form.holes,attachments:form.attachments,colorExplicit:form.colorExplicit},expectedEnclosedHoles:best.expectedHoles,selectedPixelTopology:best.measured,selectedFeatureOperations:best.featureReceipts,selected:best.index,initialLoss:attempts[0].loss,measuredLossReduction:attempts[0].loss-best.loss,attempts}};}
 // The original program and acquired contours survive both responsive layout and an
 // explicit relationship revision. Neither path invokes synthesis a second time.
 function evidence(scene,program,revision){const measured=scene.report;scene.report={...measured,kind:'constructive-original-geometry',geometryObjective:program.spec.source,generatedFormPrograms:program.receipts,composedRelations:measured.requestedRelations,sourceRelationVerification:measured.sourceRelationVerification,actualCanvasMasks:measured.realRasterObservation,selectedLayerOrder:measured.actualLayerOrder,layoutOptimization:{attempts:measured.attempts,initialLoss:measured.initialLoss,measuredLossReduction:measured.measuredLossReduction},observedOriginalImageSupplied:false,allGeometryGeneratedLocally:true,originalFormProgramsReused:!!revision||program.reused===true,semanticRealWorldRecognitionEstablished:false,professionalQualityEstablished:false,externalEffectsAuthorized:false,externalModelUsed:false};scene.session.constructedProgram=program;return scene;}
 async function compose(input,host,options={}){
  const retained=options.prior?.constructedProgram;let program;
  if(retained){if(retained.objective!==input.source.prose)throw Error('The original construction objective changed.');program={...retained,reused:true};}
  else {const spec=parse(input.brief,input.source.prose);if(spec.unknown.length)throw Error('Unrepresented geometry clauses: '+spec.unknown.map(v=>v.clause).join(' · '));const constructed=spec.forms.map(build),data={brief:input.brief+'. '+spec.relations,source:{title:input.source.title||'Original constructed geometry',kind:'source-illustration',assets:constructed.map(a=>a.asset)}};program={objective:input.source.prose,spec,data,receipts:constructed.map(a=>a.receipt),reused:false};}
  const scene=await CVAssembly.compose(program.data,host,{...options,relationText:program.spec.relations});
  return evidence(scene,program,options.revision);
 }
 return{compose,parse,build};
})();
