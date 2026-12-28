// A source-measured chromatic field shared by artistic scenes, documents and
// interfaces. Actual RGB moments from each authorized root are rechecked.
// Perceptual-space selection preserves source separation and balances roots,
// rather than selecting whichever source contains the most sampled pixels.
const CVSourceChromaticField=(()=>{
 const cl=(v,a,b)=>Math.max(a,Math.min(b,v)),period=(a,b)=>Math.min(Math.abs(a-b),360-Math.abs(a-b)),hex=v=>'#'+v.map(x=>Math.round(cl(x,0,255)).toString(16).padStart(2,'0')).join('');
 const linear=v=>{v/=255;return v<=.04045?v/12.92:((v+.055)/1.055)**2.4;},srgb=v=>255*(v<=.0031308?12.92*v:1.055*Math.pow(Math.max(0,v),1/2.4)-.055);
 function lab(v){const[r,g,b]=v.map(linear),l=Math.cbrt(.4122214708*r+.5363325363*g+.0514459929*b),m=Math.cbrt(.2119034982*r+.6806995451*g+.1073969566*b),s=Math.cbrt(.0883024619*r+.2817188376*g+.6299787005*b);return[.2104542553*l+.793617785*m-.0040720468*s,1.9779984951*l-2.428592205*m+.4505937099*s,.0259040371*l+.7827717662*m-.808675766*s];}
 function rgb(v){const[L,a,b]=v,l=(L+.3963377774*a+.2158037573*b)**3,m=(L-.1055613458*a-.0638541728*b)**3,s=(L-.0894841775*a-1.291485548*b)**3;return[4.0767416621*l-3.3077115913*m+.2309699292*s,-1.2684380046*l+2.6097574011*m-.3413193965*s,-.0041960863*l-.7034186147*m+1.707614701*s].map(x=>cl(srgb(x),0,255));}
 const dist=(a,b)=>Math.hypot(...a.map((v,i)=>v-b[i])),hue=v=>{const[r,g,b]=v.map(x=>x/255),hi=Math.max(r,g,b),lo=Math.min(r,g,b),d=hi-lo;return d<.025?null:((hi===r?(g-b)/d:hi===g?(b-r)/d+2:(r-g)/d+4)*60+360)%360;},chroma=v=>Math.hypot(v[1],v[2]);
 function compile(basis,objective,{requiredHues=[],excludedHues=[]}={}){if(basis?.explicitSourcePaletteRequested!==true)return null;const original=String(objective||''),roots=new Map(),seen=new Set(),unresolved=[];if(basis.sourcePaletteIdentityUnresolved===true)return{schema:'asterion.control.source-chromatic-field/1',state:'ambiguous-original-reference-source',originalObjective:original,actualSourceRoots:basis.candidateSourceRoots||[],unresolved:[{reason:'source-palette-identity-unresolved'}],groups:[],palette:[],physicalMaterialEstablished:false};
  for(const g of basis.paletteGroups||[]){const m=g.actualSourceColorMoments,root=g.sourceRoot,count=g.actualSamplePixelCount,fact=g.actualOriginalPaletteFactId;if(typeof root!=='string'||typeof fact!=='string'||seen.has(fact)||!Array.isArray(m)||m.length!==8||m[0]!==root||m[2]!==count||!Number.isInteger(count)||count<=0||!Array.isArray(g.meanRgb)||g.meanRgb.length!==3||!g.meanRgb.every((v,i)=>Number.isFinite(v)&&v>=0&&v<=255&&Math.abs(v-m[3+i]/count)<1e-6)){unresolved.push({reason:'source-color-moment-witness-mismatch',sourceFactId:fact});continue;}seen.add(fact);const color=g.meanRgb.map(v=>cl(v,0,255)),v=lab(color),entry={sourceRoot:root,originalFactId:fact,sourceColorMoments:m,actualSamplePixelCount:count,rgb:color,lab:v,hue:hue(color),chroma:chroma(v),derived:false};if(!roots.has(root))roots.set(root,[]);roots.get(root).push(entry);}
  if(!roots.size||roots.size>1&&basis.multiSourcePaletteScopeExplicit!==true){return{schema:'asterion.control.source-chromatic-field/1',state:'unresolved-source-chromatic-field',originalObjective:original,actualSourceRoots:[...roots.keys()],unresolved:[...unresolved,{reason:'missing-or-unqualified-multiple-original-color-roots'}],groups:[],palette:[],physicalMaterialEstablished:false};}
  let groups=[];for(const [root,rows]of roots){const sum=rows.reduce((a,r)=>a+r.actualSamplePixelCount,0);for(const r of rows){r.rootRelativeWeight=r.actualSamplePixelCount/sum;r.weight=r.rootRelativeWeight/roots.size;groups.push(r);}}
  groups=groups.sort((a,b)=>b.weight-a.weight);const allCandidates=groups.filter(g=>g.hue!==null&&!excludedHues.some(h=>period(h,g.hue)<24));const exactRequested=/\b(?:exact|identical|unchanged|verbatim)\b[^.!?]{0,40}\b(?:palette|colou?rs?|pigments?)\b/i.test(original),mode=basis.sourcePaletteCompositionMode||'source-palette-relationship-preservation';
  const work=Number.isSafeInteger(basis.actualSourceChromaticWorkGrant)?basis.actualSourceChromaticWorkGrant:Math.max(1,groups.length*groups.length*2),assignmentReserve=Math.floor(work/3);let selectionWork=work-assignmentReserve;
  const byRoot=new Map([...roots.keys()].map(root=>[root,[]])),active=[];for(const row of allCandidates)byRoot.get(row.sourceRoot).push(row);
  if(allCandidates.length*groups.length<=selectionWork){active.push(...allCandidates);selectionWork-=allCandidates.length*groups.length;}
  else{
   // Maintain nearest admitted perceptual distance incrementally; one
   // original inventory scan per addition, not repeated nested scans over
   // every previously admitted representative.
   const represented=new Set(),rootCounts=new Map(),nearest=new Map(),scan=allCandidates.length,addition=groups.length+scan;
   const add=row=>{active.push(row);represented.add(row.originalFactId);rootCounts.set(row.sourceRoot,(rootCounts.get(row.sourceRoot)||0)+1);for(const q of byRoot.get(row.sourceRoot)){const d=dist(q.lab,row.lab);nearest.set(q.originalFactId,Math.min(nearest.get(q.originalFactId)??Infinity,d));}selectionWork-=addition;};
   for(const rows of byRoot.values()){if(rows.length&&selectionWork>=addition)add(rows[0]);}
   while(selectionWork>=addition+scan){selectionWork-=scan;let best=null;
    for(const row of allCandidates){if(represented.has(row.originalFactId))continue;const novelty=nearest.get(row.originalFactId)??1,score=novelty*Math.sqrt(row.rootRelativeWeight)/(1+(rootCounts.get(row.sourceRoot)||0));if(!best||score>best.score)best={row,score};}
    if(!best)break;add(best.row);
   }
   if(active.length<allCandidates.length)unresolved.push({reason:'chromatic-source-candidate-frontier-resource-deferred',actualSourceCandidateCount:allCandidates.length,actualAdmittedCandidateCount:active.length,actualDeferredSourceRoots:[...roots.keys()].filter(root=>!rootCounts.has(root))});
  }
  const candidates=active;
  // Weighted medoid plus source coverage, not arbitrary name-hash colors.
  // Neutral measured groups remain useful backdrop witnesses, but cannot
  // invent a chromatic accent. Explicit hue exclusions dominate source use.
  const score=g=>groups.reduce((a,r)=>a+r.weight*dist(g.lab,r.lab),0)-.12*g.chroma-.025*g.weight,ranked=candidates.map(g=>({g,score:score(g)})).sort((a,b)=>a.score-b.score).map(v=>v.g);let primary=ranked[0]||null,secondary=null;
  if(mode==='source-chromatic-contrast'&&roots.size>1){let best=-1;for(const a of candidates){for(const b of candidates){if(selectionWork<=0)break;selectionWork--;if(a.sourceRoot===b.sourceRoot)continue;const s=dist(a.lab,b.lab)*(.7+.3*Math.sqrt(a.rootRelativeWeight*b.rootRelativeWeight));if(s>best){best=s;primary=a;secondary=b;}}if(selectionWork<=0)break;}if(!secondary)unresolved.push({reason:'source-cross-root-contrast-comparison-unresolved-under-grant'});}
  if(mode==='source-chromatic-blend'&&roots.size>1&&primary){const representatives=[...roots.keys()].map(root=>ranked.filter(g=>g.sourceRoot===root)[0]).filter(Boolean);if(representatives.length===roots.size){const v=representatives.reduce((s,r)=>s.map((x,i)=>x+r.lab[i]/representatives.length),[0,0,0]),color=rgb(v),h=hue(color);if(h!==null&&!excludedHues.some(x=>period(x,h)<24)){primary={sourceRoot:null,originalFactId:null,rgb:color,lab:lab(color),hue:h,chroma:chroma(lab(color)),weight:1,rootRelativeWeight:1,derived:true,explicitSourceBlendWitnesses:representatives.map(r=>({sourceRoot:r.sourceRoot,originalFactId:r.originalFactId,actualMeasuredRgb:r.rgb}))};}else unresolved.push({reason:'combined-source-color-conflicts-with-original-hue-exclusion-or-loses-chroma'});}}
  if(primary&&!secondary){secondary=ranked.filter(x=>x!==primary&&dist(x.lab,primary.lab)>.045).sort((a,b)=>(dist(b.lab,primary.lab)*.7+b.weight*.12+(b.sourceRoot!==primary.sourceRoot?.04:0))-(dist(a.lab,primary.lab)*.7+a.weight*.12+(a.sourceRoot!==primary.sourceRoot?.04:0)))[0]||null;}
  const palette=[],buckets=new Map(),pins=new Set(),cell=.055,point=g=>g.lab.map(v=>Math.floor(v/cell)),bucket=(root,p)=>JSON.stringify([root,...p]),retain=g=>{palette.push(g);pins.add(g.originalFactId);const k=bucket(g.sourceRoot,point(g));if(!buckets.has(k))buckets.set(k,[]);buckets.get(k).push(g);};
  if(primary)retain(primary);if(secondary)retain(secondary);const roleRepresented=new Set(palette.map(g=>g.sourceRoot));for(const g of ranked){if(!roleRepresented.has(g.sourceRoot)){retain(g);roleRepresented.add(g.sourceRoot);}}
  for(const g of ranked){if(pins.has(g.originalFactId))continue;const p=point(g);let duplicate=false;for(let x=-1;x<=1&&!duplicate;x++)for(let y=-1;y<=1&&!duplicate;y++)for(let z=-1;z<=1&&!duplicate;z++)duplicate=(buckets.get(bucket(g.sourceRoot,[p[0]+x,p[1]+y,p[2]+z]))||[]).some(v=>dist(v.lab,g.lab)<cell);if(!duplicate)retain(g);}
  if(!primary)unresolved.push({reason:'no-measured-chromatic-source-group-compatible-with-objective'});if(requiredHues.length&&primary&&!requiredHues.some(h=>period(h,primary.hue)<24))unresolved.push({reason:'explicit-original-hue-takes-precedence-over-observed-source-hue'});if(exactRequested)unresolved.push({reason:'exact-original-pigment-preservation-not-established-by-relative-color-composition'});
  return{schema:'asterion.control.source-chromatic-field/1',state:primary?'conditional-source-chromatic-composition':'unresolved-source-chromatic-composition',originalObjective:original,sourcePaletteCompositionMode:mode,actualSourceRoots:[...roots.keys()],groups,palette,primary,secondary,unresolved,exactSourceColorPreservationRequested:exactRequested,sourceRootWeightsIndependentOfRasterExtent:true,actualAdmittedSourceChromaticCandidateCount:candidates.length,actualOriginalSourceChromaticCandidateCount:allCandidates.length,actualSourceChromaticWorkRemaining:Math.max(0,Math.floor(selectionWork)+assignmentReserve),actualNativeChromaticWorkGrant:work,explicitSourceBlendingDerivedNotObservedColor:primary?.derived===true,physicalMaterialEstablished:false};}
 // Joint source-role assignment optimizes the whole relation graph.
 // Existing explicit pigment and exact source identity constraints remain
 // immutable. Every accepted coordinate change reduces the same measured
 // objective, including actual incident relations and global palette reuse.
 function assign(field,model){
  if(!field?.primary)return{};const options=field.palette.filter(g=>g.hue!==null),nodes=new Map(model.nodes.map(n=>[n.id,n])),avoid={red:4,coral:13,orange:27,copper:30,gold:46,yellow:53,green:135,teal:173,turquoise:180,cyan:190,blue:216,indigo:244,purple:279,violet:268,rose:340,pink:331};
  const sourceOnly=new Map(),fixed=new Map(),edges=new Map([...nodes.keys()].map(k=>[k,[]])),eligible=new Map();
  for(const n of nodes.values()){
   if(n.virtualCompositeGroup||n.referenceAmbiguity?.length)continue;
   if(n.meaning?.explicitColor){const hue=avoid[n.meaning.explicitColor];if(Number.isFinite(hue)){const closest=options.reduce((a,g)=>!a||period(hue,g.hue)<period(hue,a.hue)?g:a,null);if(closest)fixed.set(n.id,{...closest,hue,actualExplicitColorFixed:true});}continue;}
   const roots=[...new Set((n.referenceAnchors||[]).map(a=>a.sourceRoot).filter(Boolean))],excluded=(n.excludedColor||n.originalActor?.excludedAttributeWords||[]).map(x=>avoid[x]).filter(Number.isFinite);
   if(roots.length>1)continue;sourceOnly.set(n.id,roots.length===1);
   const domain=options.filter(p=>!excluded.some(h=>period(h,p.hue)<25)&&(!roots.length||p.sourceRoot===roots[0]));if(domain.length)eligible.set(n.id,domain);
  }
  for(const r of model.relations||[]){if(!nodes.has(r.a)||!nodes.has(r.b)||r.a===r.b)continue;edges.get(r.a).push({other:r.b,kind:r.kind});edges.get(r.b).push({other:r.a,kind:r.kind});}
  const index=new Map(options.map((v,i)=>[v,i])),key=p=>p.originalFactId||'derived-source-blend',unary=p=>-.075*Math.sqrt(p.rootRelativeWeight||0)-(p===field.primary?.045:0);
  const pair=(a,b,kind)=>{const d=dist(a.lab,b.lab),explicit=a.actualExplicitColorFixed||b.actualExplicitColorFixed;const contrast=explicit?period(a.hue,b.hue)/180:d;
   if(['separated','split','overlap','behind','front','partial-cover'].includes(kind))return .22*Math.max(0,.23-contrast)**2;
   if(['contain','inside','surface-on','edge-attached'].includes(kind))return .16*Math.max(0,.14-contrast)**2+.035*contrast;
   if(['transform','flow','connect','support'].includes(kind))return .10*contrast**2;
   if(['equal-size','aligned-horizontal','aligned-vertical','aligned-left','aligned-right'].includes(kind))return .05*contrast**2;
   return .025*contrast**2;};
  const order=[...eligible.keys()].sort((a,b)=>edges.get(b).length-edges.get(a).length||String(a).localeCompare(String(b)));
  let remaining=Math.max(0,field.actualSourceChromaticWorkRemaining??field.actualNativeChromaticWorkGrant??0),iterations=0,deferred=false,best=null,initials=[];
  const totalDomain=order.reduce((n,id)=>n+eligible.get(id).length*(edges.get(id).length+2),0);
  if(!order.length)return{};
  const startCount=Math.max(1,Math.min(options.length,Math.floor(remaining/Math.max(1,totalDomain*2))));
  for(let seed=0;seed<startCount;seed++){
   const values=new Map(fixed),usage=new Map();for(const [ordinal,id]of order.entries()){const domain=eligible.get(id),rank=[...domain].sort((a,b)=>unary(a)-unary(b)||index.get(a)-index.get(b));const p=rank[seed===0?0:(seed+ordinal)%rank.length];values.set(id,p);usage.set(key(p),(usage.get(key(p))||0)+1);}
   const energy=()=>{let sum=0;for(const id of order){const p=values.get(id);sum+=unary(p);for(const r of edges.get(id)){const other=values.get(r.other);if(other&&(fixed.has(r.other)||String(id)<String(r.other)))sum+=pair(p,other,r.kind);}}for(const n of usage.values())sum+=.024*n*(n-1)/2;return sum;};
   const before=energy();let changed=true;
   while(changed&&remaining>=totalDomain){changed=false;remaining-=totalDomain;iterations++;
    for(const id of order){const old=values.get(id);usage.set(key(old),(usage.get(key(old))||1)-1);
     const local=p=>unary(p)+.024*(usage.get(key(p))||0)+edges.get(id).reduce((sum,r)=>{const other=values.get(r.other);return sum+(other?pair(p,other,r.kind):0);},0);
     let selected=old,loss=local(old);for(const p of eligible.get(id)){const score=local(p);if(score<loss-1e-10){selected=p;loss=score;}}values.set(id,selected);usage.set(key(selected),(usage.get(key(selected))||0)+1);changed||=selected!==old;
    }
   }
   deferred||=changed;const after=energy();initials.push({actualInitialAssignmentObjective:before,actualRetainedAssignmentObjective:after,actualSourceSeedOrdinal:seed,actualConverged:!changed});
   if(!best||after<best.energy){best={energy:after,values};}
   if(remaining<totalDomain)break;
  }
  const out={};if(best)for(const id of order){const p=best.values.get(id);out[id]={...p,conditionalSemanticRoleColorAssignment:true,sourceRootCorrespondenceUsed:sourceOnly.get(id)===true,exactPhysicalPigmentEstablished:false};}
  field.actualJointChromaticRoleAssignment={actualGloballyCoupledRelationCount:[...edges.values()].reduce((n,v)=>n+v.length,0)/2,actualRoleDomainCount:order.length,actualOriginalCandidateSearches:initials,actualWholeGraphSelectedObjective:best?.energy??null,actualCoordinatePasses:iterations,actualSearchResourceDeferred:deferred,actualWorkRemaining:remaining,professionalQualityEstablished:false};
  return out;
 }
 function hueIndex(field){const seen=new Set(),rows=[];for(const [i,g]of field.palette.entries()){if(!Number.isFinite(g.hue)||seen.has(g.hue))continue;seen.add(g.hue);rows.push({g,i});}rows.sort((a,b)=>a.g.hue-b.g.hue||a.i-b.i);return h=>{if(!rows.length)return null;let a=0,b=rows.length;while(a<b){const m=(a+b)>>1;if(rows[m].g.hue<h)a=m+1;else b=m;}const left=rows[(a+rows.length-1)%rows.length],right=rows[a%rows.length],dl=period(h,left.g.hue),dr=period(h,right.g.hue);return dl<dr||dl===dr&&left.i<right.i?{g:left.g,d:dl}:{g:right.g,d:dr};};}
 // The independently painted surface supplies actual RGB samples. Measure
 // the best source-hue compatibility of its *visible chromatic* regions,
 // not the producer's selected palette fields. Neutral backgrounds are
 // excluded from this particular conditional hue comparison.
 function observed(field,raster){if(!field?.primary||!raster?.p||!raster.w||!raster.h)return null;const {w,h,p}=raster,step=Math.max(1,Math.floor(Math.sqrt(w*h/4096))),counts=new Map(),nearestHue=hueIndex(field);let total=0,error=0,sourceRootHits=new Map(),colorGroups=[];for(let y=0;y<h;y+=step)for(let x=0;x<w;x+=step){const j=(y*w+x)*4,v=[p[j],p[j+1],p[j+2]],l=lab(v),hueValue=hue(v);if(p[j+3]<170||hueValue===null||chroma(l)<.045)continue;const best=nearestHue(hueValue);if(best){total++;error+=best.d;const key=best.g.originalFactId||'derived-source-blend';counts.set(key,(counts.get(key)||0)+1);if(best.d<=25&&best.g.sourceRoot)sourceRootHits.set(best.g.sourceRoot,(sourceRootHits.get(best.g.sourceRoot)||0)+1);}}
 for(const g of field.palette)colorGroups.push({actualSourceFactId:g.originalFactId,sourceRoot:g.sourceRoot,conditionalNearestPaintedPixelCount:counts.get(g.originalFactId||'derived-source-blend')||0});return{actualPaintedChromaticSampleCount:total,actualSampledHueNearestSourceMeanDistance:total?error/total:null,actualConditionalSourceHueCoverage:colorGroups,actualRootAssociatedVisibleHueSamples:Object.fromEntries(sourceRootHits),actualPixelsObserved:true,exactPigmentMatchEstablished:false,professionalQualityEstablished:false};}
 function observedDom(field,root){if(!field?.primary||!root)return null;const colors=[],bounds=root.getBoundingClientRect(),nearestHue=hueIndex(field);for(const n of [root,...root.querySelectorAll('button,input,select,textarea,a,h1,h2,h3,p,section,article,.surface,.card')].slice(0,320)){const box=n.getBoundingClientRect(),style=getComputedStyle(n);if(box.width<=0||box.height<=0||box.right<=bounds.left||box.left>=bounds.right||style.display==='none'||style.visibility==='hidden'||Number(style.opacity)<=0)continue;for(const role of ['color','backgroundColor','borderTopColor']){const raw=style[role],match=/^rgba?\(\s*([\d.]+),\s*([\d.]+),\s*([\d.]+)(?:,\s*([\d.]+))?\s*\)$/i.exec(raw||'');if(!match||match[4]!==undefined&&Number(match[4])<.9)continue;const color=match.slice(1,4).map(Number),h=hue(color);if(h===null||chroma(lab(color))<.045)continue;const nearest=nearestHue(h);if(nearest)colors.push({actualComputedColorRole:role,actualComputedRgb:color,actualVisibleElementExtent:[box.width,box.height],conditionalNearestSourceFactId:nearest.g.originalFactId,conditionalNearestSourceRoot:nearest.g.sourceRoot,actualHueDistance:nearest.d});}}return{actualVisibleDomChromaticRoleCount:colors.length,actualObservedComputedColorRoleEvidence:colors,actualMeanConditionalSourceHueDistance:colors.length?colors.reduce((v,r)=>v+r.actualHueDistance,0)/colors.length:null,actualDomStyleObserved:true,actualPaintedRasterObserved:false,exactPigmentMatchEstablished:false,professionalQualityEstablished:false};}
 return{compile,assign,observed,observedDom};
})();
