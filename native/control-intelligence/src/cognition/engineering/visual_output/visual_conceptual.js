// Invent an original visual language for an unfamiliar concept graph. A
// concept is not a named object template: geometry is synthesized from visual
// descriptors, functional role, spatial constraints and optional source
// observations. Symbolic forms never assert a figurative likeness.
const CVConceptual=(()=>{
 const P=192,TAU=Math.PI*2,NS='http://www.w3.org/2000/svg',cl=(v,a,b)=>Math.max(a,Math.min(b,v)),
  el=(t,a={},v)=>{const n=document.createElementNS(NS,t);for(const[k,x]of Object.entries(a))n.setAttribute(k,String(x));if(v!==undefined)n.textContent=v;return n;},
  words=s=>(s.toLowerCase().match(/[\p{L}\p{N}]+/gu)||[]);
 const hash=s=>{let h=2166136261;for(const c of s){h=Math.imul(h^c.codePointAt(0),16777619)>>>0;}return h;};
 const hsl=(h,s,l)=>'hsl('+Math.round((h+360)%360)+','+Math.round(s)+'%,'+Math.round(l)+'%)';
 const colors={red:4,coral:13,orange:27,copper:30,gold:46,yellow:53,green:135,teal:173,turquoise:180,cyan:190,blue:216,indigo:244,purple:279,violet:268,rose:340,pink:331};
 const visualModifiers=/\b(?:dark|bright|light|luminous|glowing|transparent|translucent|glass|metallic|soft|matte|large|small|tiny|tall|short|wide|narrow|slender|elongated|round|rounded|circular|oval|elliptical|angular|faceted|sharp|polygonal|fragmented|layered|hollow|open|solid|smooth|curved|symmetric|asymmetric|radial|linear|vertical|horizontal|red|coral|orange|copper|gold|yellow|green|teal|turquoise|cyan|blue|indigo|purple|violet|rose|pink)\b/gi;
 const relationPatterns=[...CVConstraintGraph.patterns,
  ['contain',/\b(?:contains?|encloses?|surrounds?|encircles?|holds? within)\b/i],
  ['inside',/\b(?:inside|within|nested in|in the aperture of)\b/i],
  ['left',/\b(?:left of|to the left of|west of)\b/i],['right',/\b(?:right of|to the right of|east of)\b/i],
  ['above',/\b(?:above|overhead|north of)\b/i],['below',/\b(?:below|beneath|south of)\b/i],
  ['behind',/\b(?:behind|underlapping)\b/i],['front',/\b(?:in front of|covering part of)\b/i],['overlap',/\b(?:overlaps?|intersects?)\b/i],
  ['larger',/\b(?:larger than|bigger than)\b/i],['smaller',/\b(?:smaller than)\b/i],['adjacent',/\b(?:beside|next to|adjacent to|near)\b/i],
  ['flow',/\b(?:flows? to|flows? toward|feeds?|sends? to|channels? to|delivers? to|passes? to|transfers? to)\b/i],
  ['collect',/\b(?:collects?|receives?|gathers?|absorbs?|draws? from)\b/i],
  ['transform',/\b(?:transforms? into|converts? into|becomes?|evolves? into)\b/i],
  ['connect',/\b(?:connects? to|links? to|bridges? to|joins?)\b/i],
  ['support',/\b(?:supports?|balances?|stabilizes?|protects?)\b/i],['split',/\b(?:divides?|separates?|distributes?)\b/i]
 ];
 const relationMatch=t=>{let options=[];for(const [kind,re]of relationPatterns){const m=t.match(re);if(m)options.push({kind,text:m[0],index:m.index});}return options.sort((a,b)=>a.index-b.index||b.text.length-a.text.length)[0]||null;};
 function strip(s){return s.trim().replace(/^(?:draw|show|create|make|depict|illustrate|place|add|form)\s+/i,'').replace(/^(?:a|an|the|one)\s+/i,'').replace(/\s+(?:is|are|should be|must be)$/i,'').replace(/^["“]|["”]$/g,'').trim();}
 function descriptor(phrase){
  let p=strip(phrase);const mods=(p.match(visualModifiers)||[]).map(v=>v.toLowerCase()),semantic=p.replace(visualModifiers,' ').replace(/\b(?:a|an|the|with|of|made of|like)\b/gi,' ').replace(/\s+/g,' ').trim();
  const normalized=(semantic||p).toLowerCase(),label=semantic||p,aliases=[normalized,words(normalized).at(-1)].filter(Boolean);
  return{label,normalized,aliases,phrase:p,modifiers:[...new Set(mods)]};
 }
 // Bind a source mention through the same identity projection used during
 // construction. Surface decoration is evidence about appearance, not an ID.
 // Exact semantic identities outrank aliases; unresolved aliases never pick
 // the first actor, which would silently substitute a different participant.
 function bindMention(nodes,phrase){
  const mention=descriptor(phrase),exact=nodes.filter(n=>n.normalized===mention.normalized),
   candidates=exact.length?exact:nodes.filter(n=>(n.aliases||[]).includes(mention.normalized));
  const compatible=candidates.filter(n=>{const a=new Set(n.modifiers||[]),color=mention.modifiers.filter(v=>Object.hasOwn(colors,v));return !color.length||!Object.keys(colors).some(v=>a.has(v))||color.some(v=>a.has(v));});
  const selected=compatible.length===1?compatible[0]:null;
  return{node:selected,receipt:{originalMention:phrase,projectedSemanticIdentity:mention.normalized,originalAppearanceModifiers:mention.modifiers,candidateIds:candidates.map(n=>n.id),compatibleCandidateIds:compatible.map(n=>n.id),selectedId:selected?.id||null,uniqueSourceBindingEstablished:!!selected,physicalIdentityEstablished:false}};
 }
 function shapeMeaning(node,model){
  const t=node.descriptions.map(x=>x.text).join(' ').toLowerCase(),m=new Set(node.modifiers),has=(...v)=>v.some(x=>m.has(x));
  const hueWord=Object.keys(colors).find(v=>m.has(v)),refs=node.referenceAnchors||[],
   degree=model.relations.filter(r=>r.a===node.id||r.b===node.id),
   incoming=degree.filter(r=>r.b===node.id&&['flow','transform','connect'].includes(r.kind)||r.a===node.id&&r.kind==='collect').length,
   outgoing=degree.filter(r=>r.a===node.id&&['flow','transform','connect','split'].includes(r.kind)||r.b===node.id&&r.kind==='collect').length,
   contained=degree.filter(r=>r.a===node.id&&r.kind==='contain'||r.b===node.id&&r.kind==='inside'),contains=contained.length>0;
  let aspect=has('tall','slender','vertical')?.62:has('wide','horizontal')?1.65:1;
  if(!has('tall','slender','vertical','wide','horizontal')&&refs.length){const b=refs[0].normalizedSourceBounds;aspect=cl((b[2]-b[0])/Math.max(.02,b[3]-b[1]),.6,1.7);}
  const geometry=/\b(?:triangle|triangular)\b/.test(t)?'triangle':/\b(?:rectangle|rectangular|square|box)\b/.test(t)?'quadrilateral':/\b(?:diamond|rhombus)\b/.test(t)?'diamond':/\b(?:disk|disc|circle|circular|sphere|orb|oval|ellipse|elliptical|ring|annulus)\b/.test(t)?'radial':has('angular','faceted','sharp','polygonal')?'faceted':'invented-contour',
   hollow=contains||has('hollow','open')||/\b(?:ring|annulus|aperture)\b/.test(t),
   explicitSolid=has('solid')||/\bno (?:hole|aperture|opening)s?\b/.test(t),
   reflection=!has('asymmetric'),explicitSymmetry=has('symmetric'),fractured=has('fragmented'),layers=has('layered')?3:has('glass','translucent','metallic')?2:1;
  if(hollow&&explicitSolid)throw Error(node.label+': required containment/hollow geometry contradicts an explicitly solid or aperture-free form.');
  return{geometry,aspect,hollow,explicitSolid,apertureCount:hollow?Math.max(1,contained.length):0,reflection,explicitSymmetry,fractured,layers,incoming,outgoing,contains,explicitColor:hueWord||null,
   sizeIntent:has('large','tall','wide')?'large':has('small','tiny')?'small':'unspecified',material:has('glass','transparent','translucent')?'translucent':has('metallic')?'metallic':has('matte','soft')?'matte':'unspecified',
   referenceAspectUsed:refs.length>0&&aspect!==1};
 }
 function model(input,changes={}){
  const source=input.source,body=source.prose,clauses=CVObjective.clauses(body),nodes=[],relations=[],unknown=[],aliases=new Map(),metaphorClauses=[],groupRelations=[];
  if(clauses.length>48)throw Error('Use a bounded conceptual illustration objective.');
  const register=(phrase,sourcePart,descriptorOnly=false)=>{
   const d=descriptor(phrase);if(!d.label||d.label.length>100||words(d.label).length>9)return null;
   let node=nodes.find(x=>x.normalized===d.normalized);
   if(!node&&!descriptorOnly){const candidates=nodes.filter(x=>x.aliases.includes(d.normalized));if(candidates.length>1)return null;if(candidates.length===1)node=candidates[0];}
   if(!node){node={id:'concept-'+(nodes.length+1),label:d.label,normalized:d.normalized,aliases:d.aliases,modifiers:[],descriptions:[],referenceAnchors:[]};nodes.push(node);if(nodes.length>6)throw Error('This independent composition currently supports at most six distinct original concepts.');}
   node.modifiers=[...new Set([...node.modifiers,...d.modifiers])];node.descriptions.push(sourcePart);return node;
  };
  for(const clause of clauses){
   const text=clause.text;const group=typeof CVGroupGeometry==='undefined'?null:CVGroupGeometry.parseClause(clause);if(group){if(group.unresolved){unknown.push({source:clause,reason:group.unresolved});continue;}const resolved=CVGroupGeometry.bind(group,phrase=>{const existing=bindMention(nodes,phrase);if(existing.receipt.candidateIds.length&&!existing.node)return null;const local=text.indexOf(phrase),witness=local>=0?CVObjective.span(body,clause.start+local,clause.start+local+phrase.length):null;if(!witness||/\b(?:and|or|but|between|around)\b/i.test(phrase))return null;const n=existing.node||register(phrase,witness);return n?{id:n.id,sourceMention:witness,originalIdentity:n.label}:null;});if(resolved.unresolved)unknown.push({source:clause,reason:resolved.unresolved});else groupRelations.push(resolved);continue;}const metaphor=text.match(/^(.+?)\s+(?:symboli[sz]es|represents|evokes|serves as a metaphor for)\s+(.+)$/i);if(metaphor){metaphorClauses.push({subject:metaphor[1],association:metaphor[2],source:clause});continue;}const r=relationMatch(text);
   if(r){
    const pre=text.slice(0,r.index),post=text.slice(r.index+r.text.length),negative=/\b(?:not|never|no|without|avoid|except)\s*(?:be|is|are)?\s*$/i.test(pre);
    if(negative){unknown.push({source:clause,reason:'Negated relation must be expressed as a positive separation/absence constraint before construction'});continue;}
    const left=CVObjective.span(body,clause.start,clause.start+r.index),right=CVObjective.span(body,clause.start+r.index+r.text.length,clause.end);
    // Multiple unexplained conjunctions are not silently reduced to one relation.
    if(relationMatch(post)||/\b(?:and|or|but)\b/i.test(left.text)||/\b(?:and|or|but)\b/i.test(right.text)){unknown.push({source:clause,reason:'Multiple relation operands need separate clauses for unambiguous binding'});continue;}
    const a=register(pre,left),b=register(post,right);
    if(!a||!b||a.id===b.id){unknown.push({source:clause,reason:'Relation endpoint is ambiguous or absent'});continue;}
    relations.push({id:'relation-'+(relations.length+1),a:a.id,b:b.id,kind:r.kind,originalPredicate:r.text,source:clause,predicateSpan:[clause.start+r.index,clause.start+r.index+r.text.length],origin:'original-objective',conditional:false});
   }else{
    const attr=text.match(/^(.+?)\s+(?:is|are|should be|must be)\s+(.+)$/i);
    if(attr){const binding=bindMention(nodes,attr[1]),n=binding.node||(binding.receipt.candidateIds.length===0?register(attr[1],CVObjective.span(body,clause.start,clause.end-attr[2].length-3)):null);if(!n){unknown.push({source:clause,reason:'Attribute subject unresolved or ambiguous',originalMentionBinding:binding.receipt});continue;}
     if(/\b(?:not|without|no)\b/i.test(attr[2])&&!/\bno (?:hole|aperture|opening)s?\b/i.test(attr[2])){unknown.push({source:clause,reason:'Unresolved visual attribute negation'});continue;}
     n.descriptions.push(clause);n.modifiers=[...new Set([...n.modifiers,...((attr[2].match(visualModifiers)||[]).map(v=>v.toLowerCase()))])];
    }else if(/^(?:draw|show|create|make|depict|illustrate|place|add|form)\b/i.test(text)){if(!register(text,clause))unknown.push({source:clause,reason:'Unresolved concept'});}
    else if(/\b(?:composition|background|palette|style|lighting|negative space|visual identity|mood|atmosphere|feeling|emotion)\b/i.test(text)||source.reference&&/^(?:use|retain|reference|adapt)\s+(?:the\s+)?(?:reviewed|selected|original)\s+(?:source|image|scene|arrangement|document|diagram)/i.test(text)){/* style constraints handled below */}
    else unknown.push({source:clause,reason:'No supported visual relation or concept declaration'});
   }
  }
  const reference=source.reference,shared=source.sharedVisualGoalEvidence;
  if(reference?.kind==='reviewed-visual-design'&&reference.worldTruthEstablished===false&&reference.newImageRead===false){
   const available=reference.sourceNodes||[],eligible=new Set((shared?.candidateVisualGoalGroundings||[]).filter(v=>v.semanticAlignmentAloneNotSourceTruth===true).map(v=>v.sourceNode?.id));
   for(const node of nodes){const nt=new Set(words(node.label)),candidates=available.filter(n=>n.originalLabels?.some(l=>{const t=words(l.text);return t.length&&t.every(v=>nt.has(v))||eligible.has(n.id)&&t.some(v=>nt.has(v));}));
    if(candidates.length===1&&(candidates[0].componentKind!=='conditional-learned-concept-region'||candidates[0].originalWitness?.fitOnlyAcceptanceAndSeparationSatisfied===true))node.referenceAnchors=[candidates[0]];
    else if(candidates.length===1)node.referenceAmbiguity=[candidates[0].id];
    else if(candidates.length>1)node.referenceAmbiguity=candidates.map(n=>n.id);
   }
   if(!nodes.length&&/\b(?:reviewed|source|original)\b/i.test(input.brief)){
    for(const n of available.slice(0,6)){const label=n.originalLabels?.[0]?.text||'Source region '+(nodes.length+1),node=register(label,{text:label,start:null,end:null,sourceNodeId:n.id},true);if(node)node.referenceAnchors=[n];}
    for(const e of reference.sourceRelations||[]){const a=nodes.find(n=>n.referenceAnchors.some(v=>v.id===e.from)),b=nodes.find(n=>n.referenceAnchors.some(v=>v.id===e.to));if(a&&b&&a!==b)relations.push({id:'relation-'+(relations.length+1),a:a.id,b:b.id,kind:'connect',originalPredicate:e.originalRelationLabel,origin:'conditional-reviewed-source',conditional:true,sourceFactIds:e.sourceFactIds,source:e.originalWitness});}
   }
  }
  for(const association of metaphorClauses){const binding=bindMention(nodes,association.subject);if(!binding.node)unknown.push({source:association.source,reason:'Original metaphor subject is unresolved or ambiguous',binding:binding.receipt});else association.actorId=binding.node.id;}if(!nodes.length)throw Error('The original objective did not establish concepts to visualize.');
  const styleText=input.brief+' · '+clauses.filter(c=>/\b(?:composition|background|palette|style|lighting|negative space|visual identity)\b/i.test(c.text)).map(c=>c.text).join(' · ');
  const style=CVObjective.qualifiers(styleText,{ground:{dark:/\b(dark|midnight|nocturnal)\b/i,light:/\b(light|bright|ivory)\b/i},tone:{warm:/\b(warm|amber|copper)\b/i,cool:/\b(cool|icy|glacial)\b/i},structure:{faceted:/\b(faceted|angular|geometric)\b/i,fluid:/\b(fluid|organic|flowing)\b/i},orientation:{portrait:/\b(portrait|vertical poster)\b/i,landscape:/\b(landscape|horizontal)\b/i,square:/\b(square|album cover)\b/i},labeling:{labels:/\b(labelled|labeled|labels)\b/i,unlabeled:/\b(unlabelled|unlabeled|label-free)\b/i}});
  if(style.conflicts.length)unknown.push({source:{text:styleText,start:null,end:null},reason:'Conflicting global visual attributes',conflicts:style.conflicts});
  const author=source.authorVisualPreferenceEvidence||null,appliedAuthorOrders=[];
  const preference=(domain,values,fallback)=>{const explicit=style.requirements.some(r=>r.domain===domain);if(explicit)return style.choose(domain,fallback);
   for(const order of author?.orders||[]){const chosen=Object.entries(values).find(([_,v])=>v===order.preferredFeature),other=Object.entries(values).find(([_,v])=>v===order.otherFeature);
    if(chosen&&other){appliedAuthorOrders.push({...order,visualDomain:domain,selectedDefault:chosen[0],originalObjectiveNotOverridden:true});return chosen[0];}}
   return style.choose(domain,fallback);
  };
  const p={ground:preference('ground',{dark:'dark background',light:'light background'},'dark'),tone:preference('tone',{warm:'warm palette',cool:'cool palette'},'cool'),
   structure:preference('structure',{faceted:'angular forms',fluid:'smooth forms'},'fluid'),orientation:style.choose('orientation','landscape'),
   labels:style.choose('labeling',/\b(?:diagram|explain|educational)\b/i.test(input.brief)?'labels':'unlabeled')==='labels',labelingExplicit:style.requirements.some(r=>r.domain==='labeling'),reserve:styleText.match(/\b(?:negative space|empty space|blank space|breathing room)(?:\s+\w+){0,4}?\s+(left|right|top|bottom)\b/i)?.[1]?.toLowerCase()||null,...changes.style,sourceAttributeConstraints:style.requirements};
  p.toneConstrained=style.requirements.some(r=>r.domain==='tone')||appliedAuthorOrders.some(r=>r.visualDomain==='tone')||changes.style?.tone!==undefined;
  const m={nodes,relations,unknown,originalGroupSpatialRelations:groupRelations,authoredMetaphorClauses:metaphorClauses,source:body,brief:input.brief,title:source.title||'Original conceptual composition',p,referenceRoots:reference?.sourceRoots||[],
   sourceReferenceOpenQuestions:shared?.independentOpenEvidenceQuestions||[],conditionalSourceLayoutTransfers:shared?.conditionalVisualObjectiveTransfer||[],authorEvidence:author,appliedAuthorOrders,symbolicOnly:true};
  if(typeof CVSceneRevision!=='undefined')CVSceneRevision.applyRelations(m,changes);m.activeRevision=changes.activeRevision||null;for(const n of nodes){n.meaning={...shapeMeaning(n,m),...(changes.geometry?.[n.id]||{})};
   const explicitLayers=n.modifiers.some(v=>['layered','matte','glass','translucent','metallic'].includes(v))||changes.geometry?.[n.id]?.layers!==undefined;
   if(!explicitLayers){const pref=author?.orders?.find(v=>['layered forms','restrained forms'].includes(v.preferredFeature)&&['layered forms','restrained forms'].includes(v.otherFeature));if(pref){n.meaning.layers=pref.preferredFeature==='layered forms'?3:1;appliedAuthorOrders.push({...pref,visualDomain:'material-layers',conceptId:n.id,selectedDefault:n.meaning.layers,originalObjectiveNotOverridden:true});}}
   if(n.meaning.fractured)m.unknown.push({source:n.descriptions[0],reason:'Disconnected fragmented silhouettes are not represented by this coherent contour program'});}
  return m;
 }
 // Original glyph synthesis: a continuous radial contour evolves from
 // structural role and descriptive constraints. It is not a lookup of icons.
 function vertices(n,profile){
  const m=n.meaning,geometry=m.geometry,points=geometry==='triangle'?3:geometry==='quadrilateral'||geometry==='diamond'?4:geometry==='faceted'?profile.lobes*2:72,
   result=[],w=profile.size*Math.min(1,m.aspect),h=profile.size*Math.min(1,1/m.aspect),theta0=geometry==='quadrilateral'?Math.PI/4:-Math.PI/2;
  for(let i=0;i<points;i++){
   const a=theta0+TAU*i/points,roleWave=.025*(m.incoming-m.outgoing)*Math.cos(a),
    pulse=geometry==='invented-contour'?profile.amplitude*Math.cos(profile.lobes*a)+roleWave:geometry==='faceted'?profile.amplitude*(i%2?-.4:1):0,
    symmetry=m.reflection?0:.04*Math.sin(3*a+profile.phase),r=1+pulse+symmetry;
   result.push([96+Math.cos(a)*w*.5*r,96+Math.sin(a)*h*.5*r]);
  }return result;
 }
 function trace(ctx,pts){ctx.beginPath();for(let i=0;i<pts.length;i++)i?ctx.lineTo(...pts[i]):ctx.moveTo(...pts[i]);ctx.closePath();}
 // The same owned source geometry solver packs an arbitrary physically
 // resolvable number of independent cavities into an actual foreground
 // mask. It searches available interior distance, not a shrinking 1/N ring.
 function pointIn(x,y,poly){let inside=false;for(let i=0,j=poly.length-1;i<poly.length;j=i++){const a=poly[j],b=poly[i];if((a[1]>y)!==(b[1]>y)&&x<(b[0]-a[0])*(y-a[1])/(b[1]-a[1])+a[0])inside=!inside;}return inside;}
 function apertureShape(x,y,r,geometry){const poly=(n,rotation,sx=1,sy=1)=>Array.from({length:n},(_,i)=>{const a=rotation+i*TAU/n;return[x+Math.cos(a)*r*sx,y+Math.sin(a)*r*sy];});switch(geometry){case'square':return poly(4,Math.PI/4);case'rectangular':return poly(4,Math.PI/4,1,.62);case'triangle':return poly(3,-Math.PI/2);case'diamond':return poly(4,0);case'elliptical':return poly(48,0,1,.63);default:return poly(48,0);}}
 function apertureContours(mask,w,h,groups,symmetric=false,scale=1){
  const count=groups.reduce((n,g)=>n+g.count,0),area=mask.reduce((n,v)=>n+Number(!!v),0);
  if(!Number.isSafeInteger(count)||count<0||count>Math.floor(area/20)||w*h!==mask.length)return null;
  if(!count)return[];
  const d=new Float32Array(w*h),limit=Math.hypot(w,h),diag=Math.SQRT2;
  for(let i=0;i<d.length;i++){const x=i%w,y=Math.floor(i/w);d[i]=mask[i]&&x&&y&&x<w-1&&y<h-1?limit:0;}
  for(let y=1;y<h;y++)for(let x=1;x<w;x++){const i=y*w+x;d[i]=Math.min(d[i],d[i-1]+1,d[i-w]+1,d[i-w-1]+diag,x+1<w?d[i-w+1]+diag:limit);}
  for(let y=h-2;y>=0;y--)for(let x=w-2;x>=0;x--){const i=y*w+x;d[i]=Math.min(d[i],d[i+1]+1,d[i+w]+1,d[i+w+1]+diag,x>0?d[i+w-1]+diag:limit);}
  const largest=d.reduce((a,b)=>Math.max(a,b),0),starting=Math.min(largest*.70,Math.sqrt(area/(Math.PI*count))*.46)*scale,axis=(w-1)/2;
  // Actual raster support, including a separating foreground margin. A
  // count that cannot be represented here remains unresolved rather than
  // being silently clipped to the former six-aperture limit.
  const minimum=2.65;
  for(let r=Math.max(minimum,starting);r>=minimum-1e-8;r=Math.max(minimum,r*.78)){
   const placed=[];let failed=false;const clearance=new Float32Array(d),margin=1.6;
   const update=(x,y)=>{const extent=r*3+margin;for(let yy=Math.max(0,Math.floor(y-extent));yy<Math.min(h,Math.ceil(y+extent));yy++)for(let xx=Math.max(0,Math.floor(x-extent));xx<Math.min(w,Math.ceil(x+extent));xx++){const i=yy*w+xx;clearance[i]=Math.min(clearance[i],Math.hypot(xx-x,yy-y)-r-margin);}};
   const candidate=(paired,center)=>{let best=null;for(let y=1;y<h-1;y++)for(let x=1;x<w-1;x++){if(center&&Math.abs(x-axis)>.51||paired&&x>=axis)continue;const i=y*w+x,mirror=w-1-x,j=y*w+mirror;if(clearance[i]<r+margin||paired&&(clearance[j]<r+margin||Math.abs(mirror-x)<2*r+2*margin))continue;
    const support=paired?Math.min(clearance[i],clearance[j]):clearance[i],centerBias=Math.hypot(x-axis,y-(h-1)/2)/Math.hypot(w,h),score=support-.03*centerBias;
    if(!best||score>best.score)best={x,y,mirror,score};}return best;};
   for(const g of groups){let remain=g.count;if(symmetric&&remain%2){const p=candidate(false,true);if(!p){failed=true;break;}placed.push({geometry:g.geometry||'radial',sourceGroup:g.sourceGroup||null,center:[p.x,p.y],points:apertureShape(p.x,p.y,r,g.geometry)});update(p.x,p.y);remain--;}
    while(remain>0){const p=candidate(symmetric,false);if(!p){failed=true;break;}for(const x of symmetric?[p.x,p.mirror]:[p.x]){placed.push({geometry:g.geometry||'radial',sourceGroup:g.sourceGroup||null,center:[x,p.y],points:apertureShape(x,p.y,r,g.geometry)});update(x,p.y);}remain-=symmetric?2:1;}if(failed)break;
   }
   if(!failed&&placed.length===count)return placed;if(r<=minimum)break;
  }return null;
 }
 function observedTopology(mask,w,h,planned=[]){const seen=new Uint8Array(mask.length);let positive=0,holes=0,count=0,diff=0,union=0;const actual=[];
  for(let i=0;i<mask.length;i++){if(mask[i])count++;const x=i%w,y=(i-x)/w,j=y*w+w-1-x;diff+=mask[i]!==mask[j];union+=mask[i]||mask[j];if(seen[i])continue;
   const lane=[i],v=mask[i];seen[i]=1;let border=false;for(let k=0;k<lane.length;k++){const a=lane[k],x=a%w,y=(a-x)/w;border||=x===0||x===w-1||y===0||y===h-1;for(const b of [x?a-1:-1,x+1<w?a+1:-1,y?a-w:-1,y+1<h?a+w:-1])if(b>=0&&!seen[b]&&mask[b]===v){seen[b]=1;lane.push(b);}}
   if(v)positive++;else if(!border){holes++;actual.push(lane);}
  }
  const matches=[],used=new Set();
  for(const plan of planned){const poly=plan.points,expected=[];const xs=poly.map(p=>p[0]),ys=poly.map(p=>p[1]);for(let y=Math.max(0,Math.floor(Math.min(...ys)));y<Math.min(h,Math.ceil(Math.max(...ys)));y++)for(let x=Math.max(0,Math.floor(Math.min(...xs)));x<Math.min(w,Math.ceil(Math.max(...xs)));x++)if(pointIn(x+.5,y+.5,poly))expected.push(y*w+x);
   const set=new Set(expected);let best=null;for(let i=0;i<actual.length;i++){if(used.has(i))continue;const inter=actual[i].reduce((n,k)=>n+Number(set.has(k)),0),union=actual[i].length+set.size-inter,iou=union?inter/union:0;if(!best||iou>best.iou)best={i,iou,inter};}
   const established=!!best&&best.iou>=.72;if(established)used.add(best.i);matches.push({actualOriginalApertureSourceGroup:plan.sourceGroup,actualConstructedGeometry:plan.geometry,actualExpectedPolygonPixelCount:set.size,actualIndependentlyObservedEnclosedComponent:established?best.i:null,actualIndependentlyObservedHolePixelCount:established?actual[best.i].length:null,actualPolygonToObservedHoleOverlap:best?.iou??0,established});
  }
  return{components:positive,holes,areaFraction:count/(w*h),reflectionMismatch:diff/Math.max(1,union),actualRasterTopologyObserved:true,actualMeasuredApertureContourEvidence:matches,allObservedHolesAccountedByDistinctConstructedContours:planned.length===holes&&matches.every(v=>v.established)};
 }
 function maskTopology(bytes,planned=[]){return observedTopology(Uint8Array.from({length:P*P},(_,i)=>bytes[i*4+3]>100?1:0),P,P,planned);}
 function glyph(n,global,learned=null){
  const m=n.meaning,sourcePartComposition=typeof CVSourcePartComposition!=='undefined'?CVSourcePartComposition.read(m.sourceProjectedPartComposition):null,seed=hash(n.label),learnedPigment=learned?.samples?.[seed%learned.samples.length]?.pigments?.[0],rgb=learnedPigment?[1,3,5].map(i=>parseInt(learnedPigment.slice(i,i+2),16)/255):null,hi=rgb?Math.max(...rgb):0,lo=rgb?Math.min(...rgb):0,d=hi-lo,learnedHue=rgb&&d>0?((hi===rgb[0]?(rgb[1]-rgb[2])/d:hi===rgb[1]?(rgb[2]-rgb[0])/d+2:(rgb[0]-rgb[1])/d+4)*60+360)%360:null,expressive=global.expressivePlan?.hasExplicitExpressiveIntent?global.expressivePlan.conceptStyleHypotheses[n.id]:null,sourceColor=global.sourceChromaticAssignments?.[n.id],baseHue=m.explicitColor?colors[m.explicitColor]:sourceColor?sourceColor.hue:expressive&&!expressive.colorLocked?expressive.conditionalHue:global.toneConstrained?((global.tone==='warm'?25:193)+(seed%5-2)*18):learnedHue??((global.tone==='warm'?25:193)+(seed%5-2)*23),
   ink=hsl(baseHue,expressive&&!expressive.colorLocked?expressive.conditionalSaturation:m.material==='matte'?39:66,(global.ground==='dark'?58:43)+(expressive&&!expressive.colorLocked?expressive.conditionalLightnessShift:0)),attempts=[];let best=null;
  for(let i=0;i<9;i++){
   const profile={size:116+(i%3)*10,lobes:3+(seed+i)%4,amplitude:expressive&&!expressive.geometryLocked?expressive.conditionalContourAmplitude*(.84+i*.04):global.structure==='faceted'?.11+i*.006:.035+i*.009,phase:(seed%360)*Math.PI/180,aperture:.38+(i%3)*.10},
    scene=document.createElement('canvas');scene.width=scene.height=P;const c=scene.getContext('2d',{willReadFrequently:true}),basePoints=m.referenceContourTransfer?.actualOriginalReferenceContour?.length>=3?m.referenceContourTransfer.actualOriginalReferenceContour.map(v=>v.slice()):vertices(n,profile),points=sourcePartComposition&&['invented-contour','faceted'].includes(m.geometry)?CVSourcePartComposition.outer(sourcePartComposition,basePoints):basePoints,vectorContours=[points];c.fillStyle=ink;trace(c,points);c.fill();const originalOuterPixels=sourcePartComposition?c.getImageData(0,0,P,P).data:null,partPrograms=sourcePartComposition?CVSourcePartComposition.paint(c,points,sourcePartComposition,baseHue,!!m.explicitColor):[];
   let aperturePrograms=[];
   if(m.hollow){const outerPixels=c.getImageData(0,0,P,P).data,outerMask=Uint8Array.from({length:P*P},(_,k)=>outerPixels[k*4+3]>100?1:0);
    const groups=m.apertureGroups?.length?m.apertureGroups:[{geometry:'radial',count:m.apertureCount,sourceGroup:null}];
    aperturePrograms=apertureContours(outerMask,P,P,groups,m.explicitSymmetry,.85+i%3*.12);
    if(!aperturePrograms){attempts.push({profile,pass:false,actualAperturePackingResourceOrGeometryUnresolved:true,actualRequestedApertureCount:m.apertureCount});continue;}
    c.globalCompositeOperation='destination-out';for(const hole of aperturePrograms){vectorContours.push(hole.points);trace(c,hole.points);c.fill();}c.globalCompositeOperation='source-over';}
   const measured=maskTopology(c.getImageData(0,0,P,P).data,aperturePrograms),loss=7*Math.abs(measured.components-1)+6*Math.abs(measured.holes-m.apertureCount)+(m.reflection?measured.reflectionMismatch*.5:0)+Math.abs(.3-measured.areaFraction)*.6,
    pass=measured.components===1&&measured.holes===m.apertureCount&&measured.allObservedHolesAccountedByDistinctConstructedContours&&measured.areaFraction>.04&&(!m.explicitSymmetry||measured.reflectionMismatch<.16);
   const sourcePartRender=sourcePartComposition?CVSourcePartComposition.measure(scene,partPrograms,originalOuterPixels):null;attempts.push({profile,measured,loss,pass,actualProjectedRenderedPartCount:sourcePartRender?.actualVisiblePartPigmentEvidenceCount??0});
   if(!best||pass&&!best.pass||pass===best.pass&&loss<best.loss)best={scene,points,vectorContours,aperturePrograms,profile,measured,loss,pass,index:i,ink,baseHue,sourcePartRender};
  }
  if(!best?.pass)throw Error(n.label+': no raster-qualified symbolic contour was synthesized.');
  const generatedVectorPath=best.vectorContours.map(points=>'M'+points.map(([x,y])=>x.toFixed(3)+' '+y.toFixed(3)).join('L')+'Z').join('');return{asset:{name:n.id,png:best.scene.toDataURL('image/png').split(',')[1],generatedVectorPath},program:{id:n.id,label:n.label,meaning:n.meaning,selected:best.index,profile:best.profile,actualTopology:best.measured,attempts,ink:best.ink,baseHue:best.baseHue,
   contourPoints:best.points,actualApertureContourPrograms:best.aperturePrograms,generatedVectorPath,actualNativeSourceProjectedPartRender:best.sourcePartRender,learnedContourOperatorsUsed:false,learnedPaletteBasis:learnedPigment||null,learnedModelDigest:learned?.digest||null,generatedOriginalProgram:true,expressiveStyleHypothesis:expressive||null,conditionalSourceChromaticAssignment:sourceColor||null,realWorldLikenessEstablished:false}};
 }
 function spatialPlan(m,compositionField=null){
  const idx=id=>m.nodes.findIndex(n=>n.id===id),constraints=[],evidence=[],spatial=new Set(['contain','inside','left','right','above','below','behind','front','overlap','larger','smaller','surface-on','edge-attached','partial-cover']);
  const add=(a,b,op,source,origin)=>{const x=idx(a),y=idx(b);if(x<0||y<0||x===y)return;if(!constraints.some(c=>c.x===x&&c.y===y&&c.op===op)){constraints.push({x,y,op,source});evidence.push({x,y,op,origin,source});}};
  for(const group of m.originalGroupSpatialRelations||[]){const c=CVGroupGeometry.compile(group,idx);if(c){constraints.push(c);evidence.push(c);}}
  for(const group of m.originalRepeatedSpatialGroups||[]){const members=group.members.map(idx).filter(i=>i>=0);if(members.length>=3){const entry={x:members[0],y:members[1],members,op:'repeated-interval',axis:group.axis,source:group.source,origin:'original-spatial-objective'};constraints.push(entry);evidence.push(entry);}}
  for(const r of m.relations.filter(r=>(spatial.has(r.kind)||CVConstraintGraph.supported(r.kind)))){
   let a=r.a,b=r.b,op=r.kind;
   if(op==='contain'){[a,b]=[b,a];op='inside-aperture';}
   else if(op==='inside')op='inside-aperture';
   else if(['right','below','front','smaller'].includes(op)){[a,b]=[b,a];op={right:'left',below:'above',front:'behind',smaller:'larger'}[op];}
   add(a,b,op,r.originalPredicate,r.origin==='view-projection'?'inferred-view-convention':'original-spatial-objective');
  }
  // Design conventions for functional relations are deliberately separate
  // from the owner's actual spatial constraints. Keep only cycle-free ranks.
  for(const a of m.nodes.filter(n=>n.meaning.sizeIntent==='large'))for(const b of m.nodes.filter(n=>n.meaning.sizeIntent==='small'))add(a.id,b.id,'larger','relative size adjective convention','inferred-size-convention');
  const functional=m.relations.filter(r=>!(spatial.has(r.kind)||CVConstraintGraph.supported(r.kind))&&!r.conditional),axis=m.p.orientation==='portrait'?'above':'left';
  const can=(a,b,op)=>{const x=idx(a),y=idx(b),queue=[y],seen=new Set();while(queue.length){const v=queue.pop();if(v===x)return false;if(seen.has(v))continue;seen.add(v);for(const r of constraints)if(r.op===op&&r.x===v)queue.push(r.y);}return true;};
  for(const r of functional){if(compositionField&&!m.p.labels&&/\b(?:artwork|artistic|illustration|fine art|art print|metaphor)\b/i.test([m.brief,m.source].join(' '))&&!/\b(?:diagram|schematic|arrow|arrows|flowchart)\b/i.test([m.brief,m.source].join(' ')))continue;let a=r.a,b=r.b;if(r.kind==='collect')[a,b]=[b,a];if(r.kind==='adjacent')continue;
   if(!constraints.some(c=>(c.x===idx(a)&&c.y===idx(b)||c.x===idx(b)&&c.y===idx(a))&&(['left','above','inside-aperture','overlap','behind'].includes(c.op)||CVConstraintGraph.supported(c.op)))&&can(a,b,axis))add(a,b,axis,'visual flow convention for '+r.id,'inferred-design-convention');
  }
  // Give otherwise unconnected concepts a deterministic, explicitly inferred
  // ordering so the visual composer has a starting spatial structure.
  if(m.nodes.length>1&&!constraints.length&&!compositionField)for(let i=1;i<m.nodes.length;i++)add(m.nodes[i-1].id,m.nodes[i].id,axis,'independent concept ordering','inferred-design-convention');
  // Explicit adjacency has no direction; the visual route must evaluate the
  // relation as proximity rather than turning it into an asserted direction.
  return{constraints,evidence};
 }
 function rgb(hex){return[1,3,5].map(i=>parseInt(hex.slice(i,i+2),16));}
 function luminance(c){return rgb(c).map(n=>n/255).map(t=>t<=.04045?t/12.92:Math.pow((t+.055)/1.055,2.4)).reduce((s,v,i)=>s+v*[.2126,.7152,.0722][i],0);}
 function contrast(a,b){const x=luminance(a),y=luminance(b);return(Math.max(x,y)+.05)/(Math.min(x,y)+.05);}
 function decorate(scene,m,programs){
  const svg=scene.svg,view=svg.viewBox.baseVal,w=view.width,h=view.height,defs=el('defs'),bg=svg.querySelector(':scope > rect')?.getAttribute('fill')||'#172129',marks=scene.report.realRasterObservation,relationProof=[];
  svg.prepend(defs);
  // Communication mode is a source-bound choice. A diagram employs explicit
  // arrows; an unlabelled artistic objective may instead express the same
  // functional graph as pigment continuity and rhythmic traces. Do not silently
  // replace arrows explicitly requested by the author.
  const artText=[m.brief,m.source].filter(Boolean).join('\n'),artistic=!m.p.labels&&/\b(?:artwork|artistic|editorial illustration|abstract illustration|visual metaphor|fine art|art print)\b/i.test(artText)&&!/\b(?:diagram|schematic|arrow|arrows|flowchart|literal direction)\b/i.test(artText),energy=m.expressivePlan?.conditionalVisualChannels?.energy||0,detailProof=[];
  // Color and material are synthesized as role-based gradients on the exact
  // vectorized foreground contours; no added layer may break tested topology.
  for(const p of programs){const g=svg.querySelector('g[data-subject="'+p.id+'"]');if(!g)continue;
   g.dataset.concept=p.id;g.setAttribute('aria-label',p.label);g.querySelector(':scope > title').textContent=p.label;if(p.actualVirtualCompositeGroupProgram)continue;
   for(const [j,path]of [...g.querySelectorAll('path')].entries()){
    const color=path.getAttribute('fill'),expressive=p.expressiveStyleHypothesis,angle=expressive&&!expressive.colorLocked?expressive.conditionalGradientAngle:45,grad=el('linearGradient',{id:'paint-'+p.id+'-'+j,x1:'0%',y1:'0%',x2:expressive&&!expressive.colorLocked?(Math.cos(angle*Math.PI/180)*100)+'%':'100%',y2:expressive&&!expressive.colorLocked?(Math.sin(angle*Math.PI/180)*100)+'%':'100%'});
    grad.append(el('stop',{offset:'0%','stop-color':color}),el('stop',{offset:'52%','stop-color':color}),el('stop',{offset:'100%','stop-color':color}));
    // Maintain contrast using the acquired pigment as the base; a subtle
    // translucent authored highlight encodes material without changing masks.
    const cv=document.createElement('canvas').getContext('2d'),safeColor=raw=>{cv.fillStyle=raw;const candidate=cv.fillStyle;return /^#[0-9a-f]{6}$/i.test(candidate)&&/^#[0-9a-f]{6}$/i.test(bg)&&contrast(candidate,bg)>=1.9?candidate:color;};
    grad.children[0].setAttribute('stop-color',safeColor(hsl(p.baseHue,expressive&&!expressive.colorLocked?expressive.conditionalSaturation*.88:p.meaning.material==='matte'?36:60,(m.p.ground==='dark'?72:54)+(expressive&&!expressive.colorLocked?expressive.conditionalLightnessShift:0))));
    grad.children[2].setAttribute('stop-color',safeColor(hsl(p.baseHue,expressive&&!expressive.colorLocked?expressive.conditionalSaturation:p.meaning.material==='metallic'?38:70,(m.p.ground==='dark'?44:31)+(expressive&&!expressive.colorLocked?expressive.conditionalLightnessShift:0))));
    const actor=m.nodes.find(n=>n.id===p.id),luminous=actor?.modifiers?.some(v=>v==='luminous'||v==='glowing');
    if(artistic&&luminous){const glow=el('radialGradient',{id:'luminance-'+p.id+'-'+j,cx:'40%',cy:'36%',r:'68%'});glow.append(el('stop',{offset:'0%','stop-color':safeColor(hsl(p.baseHue,75,95))}),el('stop',{offset:'32%','stop-color':safeColor(hsl(p.baseHue,78,79))}),el('stop',{offset:'100%','stop-color':safeColor(hsl(p.baseHue,66,43))}));defs.append(glow);path.setAttribute('fill','url(#luminance-'+p.id+'-'+j+')');detailProof.push({id:p.id,kind:'source-luminous-pigment-ramp',explicitSourceAttribute:true});}
    else{defs.append(grad);path.setAttribute('fill','url(#paint-'+p.id+'-'+j+')');}
    // Internal line rhythm follows generated contour topology and graph role,
    // not the object's name. Clipping preserves the actual measured aperture
    // and exterior silhouette, so ornament cannot obscure a contained entity.
    if(artistic&&(p.meaning.contains||p.meaning.incoming+p.meaning.outgoing>1)){
     const clipId='rhythm-clip-'+p.id+'-'+j,clip=el('clipPath',{id:clipId,clipPathUnits:'userSpaceOnUse'});clip.append(el('path',{d:path.getAttribute('d'),'clip-rule':'evenodd'}));defs.append(clip);
     const motif=el('g',{'clip-path':'url(#'+clipId+')','data-role-rhythm':p.id}),levels=p.meaning.contains?[.95,.89,.83]:[.93,.84];
     for(const [k,sc]of levels.entries()){const delta=96*(1-sc);motif.append(el('path',{d:path.getAttribute('d'),transform:'translate('+delta+' '+delta+') scale('+sc+')',fill:'none',stroke:safeColor(hsl(p.baseHue,48,m.p.ground==='dark'?86:20)),'stroke-width':.85,'stroke-opacity':.26-k*.045}));}g.append(motif);detailProof.push({id:p.id,kind:'clipped-contour-rhythm',semanticRole:p.meaning.contains?'containment':'functional-junction',lineCount:levels.length,sourceGeometryUnchanged:true});
    }
    if(p.meaning.layers>1){
     const clip=el('clipPath',{id:'layer-clip-'+p.id+'-'+j,clipPathUnits:'userSpaceOnUse'});clip.append(el('path',{d:path.getAttribute('d'),'clip-rule':'evenodd'}));defs.append(clip);
     const layer=el('g',{'clip-path':'url(#layer-clip-'+p.id+'-'+j+')','data-material-layers':p.meaning.layers});
     for(let k=1;k<p.meaning.layers;k++){const sc=1-k*.13,delta=96*(1-sc);layer.append(el('path',{d:path.getAttribute('d'),transform:'translate('+delta+' '+delta+') scale('+sc+')',fill:'none',stroke:safeColor(hsl(p.baseHue,35,m.p.ground==='dark'?83:25)),'stroke-width':1.7,'stroke-opacity':.6}));}g.append(layer);
    }
   }
  }
  const dark=m.p.ground==='dark',edge=dark?'#b4d7d4':'#345c61',layer=el('g',{'data-conceptual-connections':'true'});
  const subjects=[...svg.querySelectorAll('g[data-subject]')];svg.insertBefore(layer,subjects[0]||null);
  const mark=id=>marks[m.nodes.findIndex(n=>n.id===id)];
  const point=(a,b,at)=>{const dx=b.cx-a.cx,dy=b.cy-a.cy,f=Math.min(Math.abs((dx>0?a.right-a.cx:a.left-a.cx)/(dx||1e-6)),Math.abs((dy>0?a.bottom-a.cy:a.top-a.cy)/(dy||1e-6)));return{x:(a.cx+dx*Math.max(0,Math.min(1,f))*at)*w,y:(a.cy+dy*Math.max(0,Math.min(1,f))*at)*h};};
  // Find the actual painted contour entry on the ray rather than terminating
  // on a nominal bounding rectangle (often outside curved or hollow shapes).
  const hitContext=document.createElement('canvas').getContext('2d'),contourEntry=(id,a,b)=>{
   const group=svg.querySelector('g[data-subject="'+id+'"]'),matrix=group?.getAttribute('transform')?.match(/^matrix\(([^)]+)\)$/)?.[1]?.split(/[ ,]+/).map(Number);
   if(!matrix||matrix.length!==6||matrix[1]||matrix[2]||!matrix[0]||!matrix[3])return point(a,b,.65);
   try{const paths=[...group.children].filter(n=>n.localName==='path').map(n=>new Path2D(n.getAttribute('d'))),dx=(b.cx-a.cx)*w,dy=(b.cy-a.cy)*h,length=Math.hypot(dx,dy);if(length<1)return point(a,b,.65);const outer=point(a,b,1.18),px=a.cx*w,py=a.cy*h,travel=Math.hypot(outer.x-px,outer.y-py),steps=Math.max(16,Math.ceil(travel/1.5)),inside=(x,y)=>paths.some(path=>hitContext.isPointInPath(path,(x-matrix[4])/matrix[0],(y-matrix[5])/matrix[3],'evenodd'));
    let prior=null;for(let i=0;i<=steps;i++){const t=i/steps,x=outer.x+(px-outer.x)*t,y=outer.y+(py-outer.y)*t;if(inside(x,y)){if(prior)return{x,y};prior={x,y};}else if(prior)return prior;}if(prior)return prior;
   }catch(_){}return point(a,b,.65);
  };
  const functional=new Set(['flow','collect','transform','connect','support','split']);
  for(const r of m.relations.filter(r=>functional.has(r.kind))){
   const a=mark(r.a),b=mark(r.b);if(!a||!b)continue;const proximity=Math.hypot(a.cx-b.cx,a.cy-b.cy);
   if(r.kind==='adjacent'){relationProof.push({id:r.id,kind:r.kind,normalizedCenterDistance:proximity,established:proximity<=.52,measurement:'measured raster subject centers'});continue;}
   const rev=r.kind==='collect',from=rev?b:a,to=rev?a:b,start=artistic?contourEntry(rev?r.b:r.a,from,to):point(from,to,.98),end=artistic?contourEntry(rev?r.a:r.b,to,from):point(to,from,.98),dx=end.x-start.x,dy=end.y-start.y,l=Math.hypot(dx,dy)||1;
   let best=null;for(const bend of (artistic?[.26,-.26,.14,-.14,0,.4,-.4]:[0,.12,-.12,.24,-.24])){
    const p={x:start.x+dx*.5-dy*bend,y:start.y+dy*.5+dx*bend};let hit=0;
    for(let i=1;i<20;i++){const t=i/20,x=((1-t)**2*start.x+2*t*(1-t)*p.x+t*t*end.x)/w,y=((1-t)**2*start.y+2*t*(1-t)*p.y+t*t*end.y)/h;
     for(const other of m.nodes.filter(v=>v.id!==r.a&&v.id!==r.b)){const o=mark(other.id);if(x>o.left&&x<o.right&&y>o.top&&y<o.bottom)hit++;}
    }const loss=hit*100+(artistic?Math.abs(Math.abs(bend)-(.23+energy*.09)):Math.abs(bend));if(!best||loss<best.loss)best={p,hit,loss};
   }
   const g=el('g',{'data-conceptual-relation':r.id});g.append(el('title',{},r.originalPredicate+(r.conditional?' · conditional reviewed source':'')));
   if(artistic&&!r.conditional){
    const fromProgram=programs.find(p=>p.id===(rev?r.b:r.a)),toProgram=programs.find(p=>p.id===(rev?r.a:r.b)),id='relation-pigment-'+r.id,paint=el('linearGradient',{id,gradientUnits:'userSpaceOnUse',x1:start.x,y1:start.y,x2:end.x,y2:end.y});paint.append(el('stop',{offset:'0%','stop-color':hsl(fromProgram?.baseHue??190,55,dark?74:36)}),el('stop',{offset:'100%','stop-color':hsl(toProgram?.baseHue??190,55,dark?70:38)}));defs.append(paint);
    const side=Math.max(2,Math.min(w*.009,l*.09)),weight=1+Math.max(0,energy)*.6,curve=(offset)=>'M '+start.x+' '+start.y+' Q '+(best.p.x-dy/l*offset)+' '+(best.p.y+dx/l*offset)+' '+end.x+' '+end.y;
    for(const [offset,width,opacity]of [[-side,1.05,.48],[0,2.1,.88],[side,.9,.42]])g.append(el('path',{d:curve(offset),fill:'none',stroke:'url(#'+id+')','stroke-width':width*weight,'stroke-opacity':opacity,'stroke-linecap':'round'}));
    layer.append(g);relationProof.push({id:r.id,kind:r.kind,conditional:false,computedConnectorBoundingBoxInterferenceSamples:best.hit,visibleConnectorAuthored:true,established:best.hit===0,worldRelationshipEstablished:false,communicationMode:'artistic-pigment-continuity',originalPredicateRetained:true,visualDirectionDecodabilityEstablished:false});continue;
   }
   const path=el('path',{d:'M '+start.x+' '+start.y+' Q '+best.p.x+' '+best.p.y+' '+end.x+' '+end.y,fill:'none',stroke:edge,'stroke-width':Math.max(1.7,w*.004),'stroke-linecap':'round','stroke-dasharray':r.conditional?'5 4':r.kind==='transform'?'2 4':'none'});g.append(path);
   if(['flow','collect','transform','split'].includes(r.kind)){const vx=end.x-best.p.x,vy=end.y-best.p.y,d=Math.hypot(vx,vy)||1,ux=vx/d,uy=vy/d,k=Math.max(6,w*.012);
    g.append(el('path',{d:'M '+(end.x-k*ux+k*.55*uy)+' '+(end.y-k*uy-k*.55*ux)+' L '+end.x+' '+end.y+' L '+(end.x-k*ux-k*.55*uy)+' '+(end.y-k*uy+k*.55*ux),stroke:edge,fill:'none','stroke-width':Math.max(1.5,w*.003)}));}
   layer.append(g);relationProof.push({id:r.id,kind:r.kind,conditional:r.conditional,computedConnectorBoundingBoxInterferenceSamples:best.hit,visibleConnectorAuthored:true,established:best.hit===0,worldRelationshipEstablished:false});
  }
  const labelPlacementProof=[];
  if(m.p.labels){const labels=el('g',{'data-concept-labels':'true'});svg.append(labels);const used=[],size=Math.max(12,w*.019);
   for(const n of m.nodes){const o=mark(n.id),t=el('text',{'text-anchor':'middle','font-size':size,'font-weight':600,'font-family':'sans-serif',fill:dark?'#e1efec':'#174449','data-concept-label':n.id},n.label);labels.append(t);let best=null;
    for(const [x,y,anchor]of [[o.cx*w,o.bottom*h+size*1.25,'middle'],[o.cx*w,o.top*h-size*.45,'middle'],[o.right*w+size*.5,o.cy*h,'start'],[o.left*w-size*.5,o.cy*h,'end']]){
     t.setAttribute('x',x);t.setAttribute('y',y);t.setAttribute('text-anchor',anchor);const b=t.getBBox();let hits=0;
     for(const a of used)if(Math.min(a.x+a.width,b.x+b.width)>Math.max(a.x,b.x)&&Math.min(a.y+a.height,b.y+b.height)>Math.max(a.y,b.y))hits++;
     for(const a of marks)if(Math.min(a.right*w,b.x+b.width)>Math.max(a.left*w,b.x)&&Math.min(a.bottom*h,b.y+b.height)>Math.max(a.top*h,b.y))hits++;
     const clipped=b.x<0||b.y<0||b.x+b.width>w||b.y+b.height>h,loss=(clipped?100:0)+hits*10;if(!best||loss<best.loss)best={x,y,anchor,b,hits,clipped,loss};
    }t.setAttribute('x',best.x);t.setAttribute('y',best.y);t.setAttribute('text-anchor',best.anchor);used.push(best.b);labelPlacementProof.push({id:n.id,subjectOrLabelIntersections:best.hits,clipped:best.clipped});
   }}
  let reservedRegionEvidence=null;if(m.p.reserve){
   const wrapper=el('g',{'data-reserved-space-composition':'true'}),scale=.69,dx=m.p.reserve==='left'?w*.29:m.p.reserve==='right'?w*.02:w*.155,dy=m.p.reserve==='top'?h*.29:m.p.reserve==='bottom'?h*.02:h*.155;
   wrapper.setAttribute('transform','translate('+dx+' '+dy+') scale('+scale+')');
   for(const g of [...svg.querySelectorAll(':scope > g')])wrapper.append(g);svg.append(wrapper);
   const b=wrapper.getBoundingClientRect(),v=svg.getBoundingClientRect(),margin=m.p.reserve==='left'?(b.left-v.left)/v.width:m.p.reserve==='right'?(v.right-b.right)/v.width:m.p.reserve==='top'?(b.top-v.top)/v.height:(v.bottom-b.bottom)/v.height;
   reservedRegionEvidence={side:m.p.reserve,actualGeometryReservationFraction:margin,uniformTransformPreservesRelativeGeometry:true,established:margin>=.23};
  }
  svg.querySelector('title').textContent=m.title;svg.querySelector('desc').textContent='Original symbolic visual composition. '+m.brief+' · '+m.source;
  return{relationProof,background:bg,labelPlacementProof,reservedRegionEvidence,artisticMaterialComposition:{enabled:artistic,detailProof,conditionalAestheticJudgment:true}};
 }
 async function prepare(input,{changes={},learnedVocabulary=null,sourceFilesObservedThisOpen=false,nativeStructuredModel=null,prior=null}={}){
  const m=nativeStructuredModel||model(input,changes);if(m.unknown.length)throw Error('Unresolved conceptual objective: '+m.unknown.map(v=>v.reason+' ('+v.source.text+')').join(' · '));
  m.expressivePlan=CVExpressiveComposition.compile(m);const basis=input.source.sourceActualAppearanceBasis||input.source.semanticScenePlan?.sourceActualAppearanceBasis;m.sourceChromaticField=typeof CVSourceChromaticField==='undefined'?null:CVSourceChromaticField.compile(basis,m.source);m.sourceChromaticAssignments=m.sourceChromaticField?CVSourceChromaticField.assign(m.sourceChromaticField,m):{};for(const [id,p]of Object.entries(m.sourceChromaticAssignments)){if(m.nodes.find(n=>n.id===id)?.virtualCompositeGroup){delete m.sourceChromaticAssignments[id];continue;}const style=m.expressivePlan.conceptStyleHypotheses[id];if(style&&!style.colorLocked)style.conditionalHue=p.hue;}const requiresLearned=input.source.kind==='learned-conceptual-illustration'||input.source.kind==='reviewed-learned-conceptual-illustration'||input.source.kind==='learned-visual-artifact'||input.source.kind==='reviewed-learned-visual-artifact';
  if(requiresLearned&&!learnedVocabulary)throw Error('Select original visual forms or a previously induced data-only contour model.');
  const previous=prior?.editablePreparedProgram,canCompare=previous?.input===input&&previous?.constructed?.length===m.nodes.length&&previous?.learnedVocabulary===learnedVocabulary,revision=m.activeRevision,retainedIds=new Set(revision?.unaffectedActorIds||[]),sourceProgramReuse=[],signatures={};if(canCompare&&revision){for(const id of retainedIds){const old=previous.model.sourceChromaticAssignments?.[id];if(old)m.sourceChromaticAssignments[id]=old;else delete m.sourceChromaticAssignments[id];const priorStyle=previous.model.expressivePlan?.conceptStyleHypotheses?.[id];if(priorStyle)m.expressivePlan.conceptStyleHypotheses[id]=priorStyle;}}
  const programSignature=n=>JSON.stringify({id:n.id,label:n.label,meaning:Object.fromEntries(['geometry','aspect','hollow','explicitSolid','apertureCount','apertureGroups','reflection','explicitSymmetry','fractured','layers','explicitColor','material','referenceContourTransfer','sourceProjectedPartComposition','virtualCompositeGroup'].map(k=>[k,n.meaning[k]])),globalGround:m.p.ground,globalTone:m.p.tone,globalStructure:m.p.structure,toneConstrained:m.p.toneConstrained,expressive:m.expressivePlan?.conceptStyleHypotheses?.[n.id],sourceChromaticAssignment:m.sourceChromaticAssignments?.[n.id],learnedModel:learnedVocabulary?.digest||null});
  const constructed=m.nodes.map(n=>{const signature=programSignature(n);signatures[n.id]=signature;const existing=canCompare&&previous.constructed.find(v=>v.program.id===n.id);if(existing&&previous.programSignatures?.[n.id]===signature){sourceProgramReuse.push({actorId:n.id,priorProgramPin:previous.programPins[n.id],retainedOriginalActorGeometryAndPigmentProgram:true});return existing;}if(n.virtualCompositeGroup)return{asset:{name:n.id,virtualCompositeGroup:n.virtualCompositeGroup},program:{id:n.id,label:n.label,meaning:n.meaning,actualVirtualCompositeGroupProgram:n.virtualCompositeGroup,actualIndependentParentGlyphGenerated:false,actualTopology:null,generatedOriginalProgram:true}};const canInventFromLearned=learnedVocabulary&&!n.meaning.referenceContourTransfer&&!n.meaning.sourceProjectedPartComposition&&['invented-contour','faceted'].includes(n.meaning.geometry);
   if(canInventFromLearned){const result=CVLearnedGeometry.synthesize(n,m.p,learnedVocabulary,m.authorEvidence,n.meaning.explicitColor?colors[n.meaning.explicitColor]:m.sourceChromaticAssignments?.[n.id]?.hue??null);if(result){result.program.conditionalSourceChromaticAssignment=m.sourceChromaticAssignments?.[n.id]||null;return result;}}
   const fallback=glyph(n,{...m.p,expressivePlan:m.expressivePlan,sourceChromaticAssignments:m.sourceChromaticAssignments},learnedVocabulary);if(learnedVocabulary)fallback.program.learnedOperatorFallbackReason=canInventFromLearned?'No novel qualified silhouette satisfied all original geometry constraints':'Explicit primitive geometry retained; acquired palette used where applicable';return fallback;
  }),learnedCount=constructed.filter(v=>v.program.learnedContourOperatorsUsed).length;
  const programPins={};for(const v of constructed){const bytes=new TextEncoder().encode(JSON.stringify({program:v.program,asset:v.asset.png??v.asset.virtualCompositeGroup}));programPins[v.program.id]=[...new Uint8Array(await crypto.subtle.digest('SHA-256',bytes))].map(x=>x.toString(16).padStart(2,'0')).join('');}
  return{input,model:m,constructed,programPins,programSignatures:signatures,sourceProgramReuse,learnedCount,requiresLearned,learnedVocabulary,sourceFilesObservedThisOpen};
 }
 async function renderPrepared(prepared,stage,{width,viewModel=null,viewSemantics=null,layoutRestarts,layoutTurns,fixedBackground=null,fixedBackgroundMinimum=null,prior=null}={}){
  const {input,model:original,requiresLearned,learnedCount,learnedVocabulary,sourceFilesObservedThisOpen}=prepared,m=viewModel||original,ids=new Set(m.nodes.map(n=>n.id)),constructed=prepared.constructed.filter(v=>ids.has(v.program.id));
  if(constructed.length!==m.nodes.length)throw Error('A projected view changed an original visual program identity.');
  const compositionField=typeof CVCompositionField==='undefined'?null:CVCompositionField.compile(m,{projected:!!viewModel||!!viewSemantics}),plan=spatialPlan(m,compositionField),data={brief:m.brief+' '+m.p.ground+' '+m.p.orientation,source:{title:m.title,kind:'source-illustration',assets:m.nodes.map(n=>constructed.find(v=>v.program.id===n.id).asset)}};
  // The shared aperture/mask solver validates real transformed raster
  // contours from invented glyph programs, not nominal object rectangles.
  const nativeProgram=CVVisualRepresentation.nativeProgram(input),nativeProgramSeeds=!viewModel&&!viewSemantics&&!prior&&!m.activeRevision?CVVisualRepresentation.nativeSceneSeeds(nativeProgram,m.nodes.map(n=>n.id),m.p.orientation==='square'?1:m.p.orientation==='portrait'?.82:1.55):[];const scene=await CVAssembly.compose(data,stage,{width,layoutRestarts,layoutTurns,fixedBackground,fixedBackgroundMinimum,compositionField,nativeProgramSeeds,creativeProgram:nativeProgram,creativeRoleIds:m.nodes.map(n=>n.id),compositeGroups:m.originalCompositeGroups||[],nativeSemanticActorBudget:input.source.kind==='semantic-scene'&&input.source.semanticScenePlan?.actors?.length===m.nodes.length?input.source.actualNativeSemanticActorResourceCapacity:null,initialLayout:!viewModel&&!viewSemantics&&m.activeRevision?prior?.editableSceneLayout:null,revision:{constraints:plan.constraints,locked:m.activeRevision?.explicitPreservedActorIds?.map(id=>m.nodes.findIndex(n=>n.id===id)).filter(i=>i>=0)||[],affected:m.activeRevision?m.activeRevision.affectedActorIds.map(id=>m.nodes.findIndex(n=>n.id===id)).filter(i=>i>=0):m.nodes.map((_,i)=>i),removed:[],added:plan.constraints,survivors:[],original:'derived conceptual composition'}});
  const decoration=decorate(scene,m,m.nodes.map(n=>constructed.find(v=>v.program.id===n.id).program)),labelBoxes=[];let clipped=0,overlap=0;
  for(const t of scene.svg.querySelectorAll('[data-concept-label]')){const b=t.getBBox();if(b.x<0||b.y<0||b.x+b.width>scene.svg.viewBox.baseVal.width||b.y+b.height>scene.svg.viewBox.baseVal.height)clipped++;for(const a of labelBoxes)if(Math.min(a.x+a.width,b.x+b.width)-Math.max(a.x,b.x)>.7&&Math.min(a.y+a.height,b.y+b.height)-Math.max(a.y,b.y)>.7)overlap++;labelBoxes.push(b);}
  const report={kind:'invented-conceptual-visual-language',originalObjective:input.brief,originalConceptProse:input.source.prose,
   conceptBindings:m.nodes.map(n=>({id:n.id,label:n.label,descriptionSpans:n.descriptions,meaning:n.meaning,referenceAnchorIds:n.referenceAnchors.map(a=>a.id),referenceAmbiguity:n.referenceAmbiguity||[]})),
   originalRelations:m.relations,derivedSpatialPlan:plan.evidence,generatedGeometryPrograms:constructed.map(v=>v.program),retainedProgramPins:Object.fromEntries(m.nodes.map(n=>[n.id,prepared.programPins[n.id]])),actualOriginalProgramReuse:prepared.sourceProgramReuse||[],actualExplicitLocalRevision:m.activeRevision||null,actualSupersededOriginalRelations:m.explicitLocalSupersededOriginalRelations||[],viewProjectionSemantics:viewSemantics,originalStyleObjective:m.p,expressiveCompositionHypothesis:m.expressivePlan,conditionalOriginalSourceChromaticField:m.sourceChromaticField,conditionalSourceChromaticAssignments:m.sourceChromaticAssignments,
   actualRasterSceneEvidence:scene.report,decorativeRelationEvidence:decoration.relationProof,artisticMaterialComposition:decoration.artisticMaterialComposition,actualLabelPlacement:decoration.labelPlacementProof,reservedRegionEvidence:decoration.reservedRegionEvidence,actualLabelBounds:{checked:labelBoxes.length,clipped,overlap},
   sourceReferenceRoots:m.referenceRoots,sourceReferenceOpenQuestions:m.sourceReferenceOpenQuestions,conditionalSourceLayoutTransfers:m.conditionalSourceLayoutTransfers,authorPreferenceEvidence:m.authorEvidence,appliedAuthorPreferenceDefaults:m.appliedAuthorOrders,learnedVisualOperatorEvidence:learnedVocabulary?{modelDigest:learnedVocabulary.digest,sourceFilesObservedThisOpen,sourceReferencePins:learnedVocabulary.samples.map(a=>a.originalPngSha256),operatorSynthesizedConceptCount:learnedCount,originalFilesReopenedDuringRevision:false,sourceObservationAuthorshipReestablished:sourceFilesObservedThisOpen}:null,objectiveInterpretationEstablished:true,
   passMeasuredConstraints:(!requiresLearned||learnedCount>0)&&scene.report.passMeasuredConstraints&&!clipped&&!overlap&&decoration.relationProof.every(v=>v.established)&&decoration.labelPlacementProof.every(v=>!v.clipped&&!v.subjectOrLabelIntersections)&&(!decoration.reservedRegionEvidence||decoration.reservedRegionEvidence.established),
   originalSymbolicGeometryInvented:true,figurativeIdentityEstablished:false,sourceWorldTruthEstablished:false,professionalQualityEstablished:false,externalModelUsed:false,externalEffectsAuthorized:false,editablePrograms:true};
  // Independently measure actual painted output; only single-view artwork may
  // reframe because projected atlas views share a fixed visual registration.
  if(typeof CVCompositionCritique!=='undefined'){
   try{const critique=await CVCompositionCritique.refine(scene.svg,m,{allow:!viewModel&&!viewSemantics&&report.passMeasuredConstraints&&!m.activeRevision?.explicitPreservedActorIds?.length});
    report.independentPaintedComposition=critique.report;if(critique.svg!==scene.svg){scene.svg.replaceWith(critique.svg);scene.svg=critique.svg;}
   }catch(e){report.independentPaintedComposition={state:'raster-critique-unavailable',reason:String(e.message||e),professionalQualityEstablished:false};}
  }
  if(m.originalCompositeGroups?.length){try{const hierarchy=CVSceneHierarchy.compile(m.originalCompositeGroups,m.nodes.map(n=>n.id));report.actualNativeNestedCompositeHierarchy=await CVSceneHierarchy.finalEvidence(scene.svg,hierarchy,report.independentPaintedComposition);report.passMeasuredConstraints=report.passMeasuredConstraints&&report.actualNativeNestedCompositeHierarchy.actualAllOriginalCompositeGroupsEstablished;}catch(e){report.actualNativeNestedCompositeHierarchy={actualAllOriginalCompositeGroupsEstablished:false,reason:String(e.message||e)};report.passMeasuredConstraints=false;}}if(typeof CVCompositeGeometry!=='undefined'&&plan.constraints.some(r=>CVCompositeGeometry.supported(r.op))){try{report.actualFinalSourceCompositeGeometry=await CVCompositeGeometry.finalAssessment(scene.svg,m,plan.constraints,report.independentPaintedComposition);report.passMeasuredConstraints=report.passMeasuredConstraints&&report.actualFinalSourceCompositeGeometry?.actualAllRequestedCompositeRelationsEstablished===true;}catch(e){report.actualFinalSourceCompositeGeometry={actualAllRequestedCompositeRelationsEstablished:false,reason:String(e.message||e)};report.passMeasuredConstraints=false;}}const geometryKinds=new Set(['left','right','above','below','aligned-horizontal','aligned-vertical','adjacent','inside','contain']),visualGraph={nodes:m.nodes.map(n=>({id:n.id,role:'original-concept'})),constraints:m.relations.filter(r=>geometryKinds.has(r.kind)).map(r=>({id:r.id,a:r.kind==='contain'?r.b:r.a,b:r.kind==='contain'?r.a:r.b,kind:['inside','contain'].includes(r.kind)?'inside-bounds':r.kind,maximum:r.kind==='adjacent'?.12:undefined,hard:false,source:r.source}))};const independentObservedScene=CVVisualRepresentation.observe([{id:'final-artwork',root:scene.svg,nodes:[...scene.svg.querySelectorAll('[data-concept]')].map(n=>({id:n.dataset.concept,element:n}))}]);report.actualUnifiedVisualRepresentation=CVVisualRepresentation.assess(visualGraph,independentObservedScene);report.actualNativeUnifiedVisualProgramFeedback=CVVisualRepresentation.nativeActualAssessment(nativeProgram,independentObservedScene,{projectedIds:m.nodes.map(n=>n.id)});report.actualNativeUnifiedPlacementSearch=scene.report.actualNativeUnifiedPlacementSearch||null;
  if(m.originalGroupSpatialRelations?.length){const actual=m.nodes.map(n=>{const el=[...scene.svg.querySelectorAll('[data-concept]')].find(x=>x.dataset.concept===n.id);if(!el)return null;const bounds=el.getBoundingClientRect(),root=scene.svg.getBoundingClientRect();if(!(root.width>0&&root.height>0&&bounds.width>0&&bounds.height>0))return null;return{cx:(bounds.x+bounds.width/2-root.x)/root.width,cy:(bounds.y+bounds.height/2-root.y)/root.height,left:(bounds.x-root.x)/root.width,right:(bounds.right-root.x)/root.width,top:(bounds.y-root.y)/root.height,bottom:(bounds.bottom-root.y)/root.height};});const checks=m.originalGroupSpatialRelations.filter(g=>[g.centerId,...g.memberIds].every(id=>ids.has(id))).map(g=>{const constraint=CVGroupGeometry.compile(g,id=>m.nodes.findIndex(n=>n.id===id));return{originalGroupSource:g.source,actualFinalMountedGroupGeometry:constraint?CVGroupGeometry.measure(constraint,actual):null};});report.actualIndependentFinalGroupGeometry=checks;report.originalGroupRelationsOutsideProjectedView=m.originalGroupSpatialRelations.filter(g=>![g.centerId,...g.memberIds].every(id=>ids.has(id)));report.passMeasuredConstraints=report.passMeasuredConstraints&&checks.every(v=>v.actualFinalMountedGroupGeometry?.established===true);}if(m.sourceChromaticField&&(m.sourceChromaticField.state!=='conditional-source-chromatic-composition'||m.sourceChromaticField.exactSourceColorPreservationRequested)){report.passMeasuredConstraints=false;report.unresolvedOriginalSourcePaletteRequirement=m.sourceChromaticField.unresolved;}if(compositionField){report.actualFinalRenderedCompositionField=CVCompositionField.finalEvidence(compositionField,report.actualUnifiedVisualRepresentation);report.conditionalCompositionalGrammarPreservedOnlyAsMeasured=!!report.actualFinalRenderedCompositionField;}const framing=report.independentPaintedComposition?.selectedTransform,editableSceneLayout=!m.p.reserve&&framing&&[framing.scale,framing.x,framing.y].every(Number.isFinite)?scene.session.layout.map(v=>({x:framing.x+framing.scale*(v.x-.5),y:framing.y+framing.scale*(v.y-.5),scale:framing.scale*v.scale})):scene.session.layout;return{svg:scene.svg,model:m,report,editablePreparedProgram:prepared,editableSceneLayout};
 }
 async function compose(input,stage,options={}){const prepared=await prepare(input,options),r=await renderPrepared(prepared,stage,options);if(options.prior&&r.model.activeRevision&&typeof CVSceneRevision!=='undefined'){r.report.actualIndependentLocalSceneRevision=CVSceneRevision.assess(options.prior,r,r.model.activeRevision);r.report.passMeasuredConstraints=r.report.passMeasuredConstraints&&r.report.actualIndependentLocalSceneRevision.actualSourceRevisionAccepted;}return r;}
 return{model,descriptor,bindMention,shapeMeaning,spatialPlan,apertureContours,pointIn,observedTopology,prepare,renderPrepared,compose};
})();
