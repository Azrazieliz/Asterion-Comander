// Natural-language interaction objectives -> bounded typed requirements and a
// novel component/navigation graph. Source spans survive every inference.
// The generated prototype operates only on explicit local user entries.
const CVInterfaceGoal=(()=>{
 const words=s=>(s.toLowerCase().match(/[\p{L}\p{N}]+/gu)||[]);
 const singular=s=>{const v=s.trim().toLowerCase();return /(?:ss|us|is|series|species|news)$/.test(v)?v:v.replace(/ies$/,'y').replace(/s$/,'');};
 const slug=s=>s.toLowerCase().replace(/[^\p{L}\p{N}]+/gu,'-').replace(/^-|-$/g,'');
 const key=s=>slug(singular(s));
 const display=s=>s.replace(/[-_]/g,' ').replace(/^./u,v=>v.toUpperCase());
 const same=(a,b)=>key(a)===key(b);
 const VERBS={create:/\b(?:create|add|record|register|capture|enter|log|collect|new)\b/i,read:/\b(?:view|browse|review|inspect|open|read|see|list|display)\b/i,
  update:/\b(?:edit|update|change|modify|correct|mark|move|complete|approve)\b/i,remove:/\b(?:delete|remove|discard|erase)\b/i,
  search:/\b(?:search|find|look up)\b/i,filter:/\b(?:filter|narrow|only show)\b/i,sort:/\b(?:sort|order|rank)\b/i,
  compare:/\b(?:compare|contrast|side.by.side)\b/i,aggregate:/\b(?:summarize|summarise|count|total|overview|dashboard|group)\b/i,
  export:/\b(?:export|download)\b/i};
 const allVerbs=Object.values(VERBS).map(r=>r.source).join('|'),behaviorRe=new RegExp(allVerbs,'gi');
 const cleanEntity=v=>v.trim().replace(/^(?:an?|the|my|their|your|new|existing|all|individual|selected)\s+/i,'').replace(/^(?:each|every)\s+/i,'').replace(/["'“”]/g,'').trim();
 function phraseParts(text,offset=0){
  let depth=0,quote=false,start=0,result=[];
  const protectedRanges=[...text.matchAll(/\bbetween\s+-?\d+(?:\.\d+)?\s+and\s+-?\d+(?:\.\d+)?/gi)].map(m=>[m.index,m.index+m[0].length]);
  const push=end=>{const t=text.slice(start,end),trim=t.trim();if(trim){const s=offset+start+t.indexOf(trim);result.push({text:trim,start:s,end:s+trim.length});}};
  for(let i=0;i<text.length;i++){const ch=text[i];if(ch==='"'&&text[i-1]!=='\\')quote=!quote;if(quote)continue;if(ch==='(')depth++;else if(ch===')')depth--;
   if(depth===0&&!protectedRanges.some(([a,b])=>i>=a&&i<b)&&(ch===','||/^\s+and\s+/i.test(text.slice(i)))){push(i);const m=text.slice(i).match(/^\s+and\s+/i);if(m)i+=m[0].length-1;start=i+1;}
  }
  push(text.length);return result;
 }
 function determineType(name,part){
  const n=name.toLowerCase(),s=part.text.toLowerCase();
  if(/\b(?:boolean|yes\/no|checkbox|true\/false)\b/.test(s)||/^(?:is |has |enabled|active flag|checked)/.test(n))return'boolean';
  if(/\b(?:date|deadline|due date|birthday|day)\b/.test(n)||/\bdate field\b/.test(s))return'date';
  if(/\b(?:time|duration|hours|minutes)\b/.test(n))return /\bduration|hours|minutes\b/.test(n)?'number':'time';
  if(/\b(?:number|quantity|amount|price|cost|count|score|rating|weight|size|distance|temperature|percentage|balance|capacity)\b/.test(n)||/\b(?:numeric|integer|decimal)\b/.test(s))return'number';
  if(/\b(?:email)\b/.test(n))return'email';
  if(/\b(?:description|notes?|comment|details|summary|message|content|text body)\b/.test(n))return'textarea';
  return'text';
 }
 function field(part,source){
  let text=part.text.trim(),enumValues=null;
  const paren=text.match(/\(([^()]*)\)/),options=text.match(/\b(?:one of|options?|values?)\s*[:=]?\s*(.+)$/i);
  if(paren&&/[,|/]|\bor\b/i.test(paren[1]))enumValues=paren[1].split(/[,|/]|\bor\b/i).map(v=>v.trim()).filter(Boolean);
  else if(options)enumValues=options[1].split(/[,|/]|\bor\b/i).map(v=>v.trim()).filter(Boolean);
  const required=/\brequired\b|\bmandatory\b/i.test(text),unique=/\bunique\b/i.test(text),optional=/\boptional\b/i.test(text);
  text=text.replace(/\([^()]*\)/g,'').replace(/\b(?:one of|options?|values?)\s*[:=]?.*$/i,'').replace(/\b(?:required|mandatory|optional|unique|numeric|integer|decimal|boolean)\b/gi,'').replace(/\b(?:field|fields)\b/gi,'').trim();
  const bounds=part.text.match(/\bbetween\s+(-?\d+(?:\.\d+)?)\s+and\s+(-?\d+(?:\.\d+)?)/i);
  if(bounds)text=text.replace(bounds[0],'').trim();
  text=text.replace(/\bnonnegative\b/gi,'').replace(/^(?:a|an|the)\s+/i,'').trim();
  if(!text||text.length>64||required&&optional)return{error:'Unresolved or conflicting field definition',source:part};
  if(enumValues&&(enumValues.length<2||enumValues.length>12||new Set(enumValues.map(v=>v.toLowerCase())).size!==enumValues.length))return{error:'Ambiguous field alternatives',source:part};
  const type=enumValues?'enum':determineType(text,part),limits=bounds?[Number(bounds[1]),Number(bounds[2])]:/\bnonnegative\b/i.test(part.text)?[0,null]:null;
  if(limits&&(type!=='number'||limits[1]!==null&&limits[0]>limits[1]))return{error:'Numeric limits cannot be bound to the field',source:part};
  return{id:slug(text),label:display(text),type,enumValues,required:required&&!optional,unique,limits,explicit:true,source};
 }
 function matchEntity(text,entities){
  const hay=words(text),found=[];
  for(const e of entities){const variants=[words(e.name),words(e.plural),words(singular(e.name))].filter(x=>x.length);
   if(variants.some(v=>hay.some((_,i)=>v.every((t,j)=>hay[i+j]===t))))found.push(e);}
  return found;
 }
 function inferEntityPart(text){
  let x=cleanEntity(text).replace(/\s+(?:by|in|from|for|using|on|at|with)\b.*$/i,'').trim();
  if(!x||x.length>70||words(x).length>5||/\b(?:and|or|when|then|that|which|must|can)\b/.test(x))return null;
  return x;
 }
 function compile(input){
  const raw=input.source.prose,clauses=CVObjective.clauses(raw),entities=[],requirements=[],unresolved=[],declared=new Set();
  if(clauses.length>64)throw Error('Use a bounded interaction objective with at most sixty-four independent clauses.');
  const find=name=>entities.find(e=>same(e.name,name));
  const require=(kind,source,target,detail={})=>{const r={id:'requirement-'+(requirements.length+1),kind,source,target,...detail};requirements.push(r);return r.id;};
  const addEntity=(name,source,explicit=true)=>{
   name=cleanEntity(name);let e=find(name);if(e)return e;if(!name||name.length>64||entities.length>=8)throw Error('The entity scope is unresolved or exceeds the interface prototype domain.');
   const noun=singular(name);e={id:key(noun),name:display(noun),plural:display(name.endsWith('s')?name:noun+'s'),fields:[],operations:[],forbidden:[],source,explicit};
   entities.push(e);require('entity',source,e.id,{explicit});return e;
  };
  const addField=(e,f,part)=>{
   if(f.error){unresolved.push({source:part,reason:f.error});return;}
   if(!f.id||['id','__proto__','prototype','constructor'].includes(f.id)){unresolved.push({source:part,reason:'Reserved or empty field identity'});return;}
   const prior=e.fields.find(v=>v.id===f.id);
   if(prior){if(prior.type!==f.type||JSON.stringify(prior.enumValues)!==JSON.stringify(f.enumValues)){unresolved.push({source:part,reason:'Conflicting field representations',entity:e.id});}return;}
   e.fields.push(f);require('field',part,e.id,{field:f.id,type:f.type,explicit:f.explicit});
  };
  function addOp(e,op,source,{explicit=true,negative=false,fieldId=null}={}){
   const list=negative?e.forbidden:e.operations;if(!list.some(v=>v.op===op&&v.fieldId===fieldId)){const req=require(negative?'excluded-operation':'operation',source,e.id,{operation:op,fieldId,explicit,negative});list.push({op,fieldId,requirementId:req,source,explicit});}
  }
  // Acquire entities and fields before action binding. These are clauses of
  // ordinary objectives, not a required UI schema or prescribed screen list.
  for(const clause of clauses){
   const t=clause.text;
   const declaration=t.match(/^(?:(?:each|every|an?|the)\s+)?(.{1,64}?)\s+(?:has|have|contains|includes|stores|consists of)\s+(.+)$/i)||
    t.match(/\b(?:track|manage|record|collect|maintain|store|organize|organise|create|add|register)\s+(.{1,64}?)\s+(?:with|including|containing)\s+(.+)$/i);
   if(declaration&&!/\b(?:screen|interface|app|application|workspace|dashboard|view)\b/i.test(declaration[1])){
    const name=inferEntityPart(declaration[1]);if(!name){unresolved.push({source:clause,reason:'Entity declaration has unresolved scope'});continue;}
    const e=addEntity(name,clause),body=declaration[2],bodyStart=clause.end-body.length;
    for(const part of phraseParts(body,bodyStart))addField(e,field(part,part),part);
    const verb=Object.entries(VERBS).find(([_,re])=>re.test(t.slice(0,t.indexOf(declaration[1]))));if(verb)addOp(e,verb[0],clause);
    if(/\bmanage|maintain\b/i.test(t.slice(0,t.indexOf(declaration[1])))){addOp(e,'create',clause,{explicit:false});addOp(e,'update',clause,{explicit:false});}
    declared.add(clause.start);continue;
   }
   const named=t.match(/^(?:the\s+)?(?:entities|collections|records|workspaces)\s*(?::|are|include)\s*(.+)$/i);
   if(named){for(const v of phraseParts(named[1],clause.end-named[1].length)){const name=inferEntityPart(v.text);if(name)addEntity(name,v);else unresolved.push({source:v,reason:'Unresolved named entity'});}declared.add(clause.start);}
  }
  // Independently infer the minimal data entity from an acquisition action if
  // the user has not listed entities. Never synthesize domain facts or entries.
  if(!entities.length)for(const clause of clauses){
   const m=clause.text.match(/\b(?:manage|track|record|collect|organize|organise|maintain|register|store|browse)\s+([^.;]+?)(?:\s+(?:with|by|in|and|for|using)\b|$)/i);
   if(m){const name=inferEntityPart(m[1]);if(name){addEntity(name,clause,false);break;}}
  }
  if(!entities.length)return{state:'unresolved',source:raw,requirements,unresolved:[...unresolved,{source:{text:raw,start:0,end:raw.length},reason:'The objective does not identify a local data entity or interaction subject.'}],entities,relations:[],routes:[]};
  const relations=[];
  for(const clause of clauses){
   if(declared.has(clause.start))continue;
   const t=clause.text,relation=t.match(/^(?:each\s+)?(.+?)\s+(?:belongs to|relates to|is linked to|is assigned to|references)\s+(.+)$/i);
   if(relation){const a=find(cleanEntity(relation[1])),b=find(cleanEntity(relation[2]));if(!a||!b||a===b){unresolved.push({source:clause,reason:'Relationship target or multiplicity unresolved'});continue;}
    const f={id:b.id+'-reference',label:b.name,type:'reference',referenceEntity:b.id,required:/\bbelongs to\b/i.test(t),unique:false,explicit:true,source:clause};addField(a,f,clause);relations.push({from:a.id,to:b.id,field:f.id,source:clause,requirementId:require('relationship',clause,a.id,{other:b.id,field:f.id,explicit:true})});continue;}
   const matches=[...t.matchAll(new RegExp(behaviorRe.source,'gi'))];
   if(!matches.length){
    if(/\b(?:manage|track|maintain|organize|organise)\b/i.test(t)){const es=matchEntity(t,entities);if(es.length===1){addOp(es[0],'create',clause,{explicit:false});addOp(es[0],'update',clause,{explicit:false});continue;}}
    if(/\b(?:navigate|navigation|switch between|mobile|responsive|simple|professional|accessible|layout|theme|visual|interface|workspace|person|people|users|volunteers)\b/i.test(t)&&!/(?:must|should)\s+(?:send|sync|fetch|notify|connect|execute)/i.test(t))continue;
    unresolved.push({source:clause,reason:'No supported local interaction meaning established'});continue;
   }
   for(let i=0;i<matches.length;i++){
    const m=matches[i],end=matches[i+1]?.index??t.length,chunk=t.slice(m.index,end),prefix=t.slice(Math.max(0,m.index-40),m.index).split(/[,;]|\b(?:but|rather|instead|then)\b/i).at(-1),
     negative=/\b(?:not|never|no|without|avoid|exclude|cannot|mustn't)\b[^,;]{0,40}$/i.test(prefix),op=Object.entries(VERBS).find(([_,re])=>re.test(m[0]))?.[0];
    if(!op)continue;
    let es=matchEntity(chunk,entities);if(!es.length)es=matchEntity(t,entities);if(!es.length&&entities.length===1)es=entities;
    const source={text:chunk.trim(),start:clause.start+m.index,end:clause.start+m.index+chunk.trim().length,clauseSpan:[clause.start,clause.end]};
    if(es.length!==1){unresolved.push({source,reason:'Operation target is absent or ambiguous',operation:op});continue;}
    const e=es[0],fields=e.fields.filter(f=>words(f.label).every(w=>words(chunk).includes(w)));
    if(['filter','sort','aggregate','compare'].includes(op)&&fields.length>1&&op!=='compare'){unresolved.push({source,reason:'Operation field selection is ambiguous',operation:op,entity:e.id});continue;}
    addOp(e,op,source,{negative,fieldId:fields.length===1?fields[0].id:null});
   }
   if(/\b(?:sync|network|remote|send email|notify|background|download from|upload to|connect to|payment|authentication|login)\b/i.test(t))unresolved.push({source:clause,reason:'External or background integration is outside this locally executable prototype.'});
  }
  for(const e of entities){
   if(!e.fields.length){const f={id:'label',label:e.name+' name',type:'text',required:true,unique:false,enumValues:null,explicit:false,source:e.source};addField(e,f,e.source);}
   const label=e.fields.find(f=>/\b(name|title|label|subject)\b/i.test(f.label)&&f.type==='text')||e.fields.find(f=>f.type==='text')||e.fields[0];e.labelField=label.id;
   if(!e.operations.some(v=>v.op==='read')&&!e.forbidden.some(v=>v.op==='read'))addOp(e,'read',e.source,{explicit:false});
   for(const a of e.operations.filter(a=>e.forbidden.some(b=>b.op===a.op&&(b.fieldId===null||a.fieldId===b.fieldId))))unresolved.push({source:a.source,reason:'An operation is both required and excluded',entity:e.id,operation:a.op});
   e.operations=e.operations.filter(a=>!e.forbidden.some(b=>b.op===a.op&&(b.fieldId===null||a.fieldId===b.fieldId)));
   if(e.fields.length>20)throw Error('Entity field scope exceeds the bounded prototype domain.');
  }
  const routes=[],components=[];
  for(const e of entities){
   const ops=new Set(e.operations.map(v=>v.op)),enumeration=e.fields.find(f=>f.type==='enum'&&/\b(status|stage|state|phase|category)\b/i.test(f.label)),date=e.fields.find(f=>f.type==='date');
   // Different tasks derive genuinely different working surfaces. Explicit
   // comparison is a table; stage-oriented updating is a board; chronological
   // duties become a timeline; text-heavy review uses a detail list.
   const alternatives=[{kind:'table',score:(ops.has('compare')?8:0)+(e.fields.length>4?3:0)+1},
    {kind:'board',score:enumeration?(ops.has('update')?6:2)+(ops.has('aggregate')?2:0)+e.operations.filter(a=>a.fieldId===enumeration.id&&['update','filter','aggregate'].includes(a.op)).length*2:-Infinity},
    {kind:'timeline',score:date?(ops.has('sort')||ops.has('review')?6:3):-Infinity},
    {kind:'detail-list',score:e.fields.filter(f=>f.type==='textarea').length*3+(ops.has('read')?2:0)+2}].sort((a,b)=>b.score-a.score);
   const main={id:'view-'+e.id,entity:e.id,role:'collection',label:e.plural,kind:alternatives[0].kind,alternatives,stageField:enumeration?.id||null,dateField:date?.id||null};
   routes.push(main);components.push({id:'surface-'+e.id,route:main.id,role:'working-surface',kind:main.kind,requirements:e.operations.filter(a=>['read','compare','sort','filter','search','aggregate'].includes(a.op)).map(a=>a.requirementId)});
   if(ops.has('create')||ops.has('update'))components.push({id:'editor-'+e.id,route:main.id,role:'contextual-editor',kind:'typed-form',requirements:e.operations.filter(a=>['create','update'].includes(a.op)).map(a=>a.requirementId)});
   if(ops.has('aggregate'))routes.push({id:'overview-'+e.id,entity:e.id,role:'aggregate',label:e.name+' overview',kind:'computed-overview'});
  }
  const reference=input.source.reference||null;
  let appearance={sourceReferenceUsed:false,referenceNodeIds:[],inferredReferenceDensity:null,referenceNavigationHypothesis:null};
  if(reference?.kind==='reviewed-visual-design'&&reference.newImageRead===false&&reference.worldTruthEstablished===false){
   const n=reference.sourceNodes||[],text=n.filter(v=>v.componentKind==='admitted-text-line'),left=text.filter(v=>v.normalizedSourceBounds?.[0]<.16&&v.normalizedSourceBounds?.[2]<.36),
    top=text.filter(v=>v.normalizedSourceBounds?.[1]<.16);
   appearance={sourceReferenceUsed:n.length>0,referenceNodeIds:n.map(v=>v.id),referenceRoots:reference.sourceRoots,
    inferredReferenceDensity:n.length>20?'compact':'balanced',referenceNavigationHypothesis:left.length>=Math.max(3,top.length*1.5)?'side':top.length>=3?'top':null,
    referencePixelReconstructionEstablished:false,sourceTextUsedAsLocalRecords:false};
  }
  const shared=input.source.sharedVisualGoalEvidence;
  if(appearance.sourceReferenceUsed&&shared?.schema==='asterion.control.shared-source-visual-goal-evidence/1'&&shared.sourceTruthOrObjectiveFulfillmentEstablished===false&&shared.externalActionOrExtraCaptureAuthorized===false){
   const roots=new Set(appearance.referenceRoots),cards=(shared.candidateVisualGoalGroundings||[]).filter(v=>roots.has(v.sourceNode?.source));
   appearance.goalEvidence={sourceRoots:[...roots],candidateSourceNodes:cards.map(v=>({id:v.sourceNode.id,sourceRoot:v.sourceNode.source,exactObjectiveTermMatches:v.exactObjectiveTermMatches,conditionalLexicalRelationMatches:v.conditionalLexicalRelationMatches,semanticAlignmentAloneNotSourceTruth:true})),
    unresolvedObjectiveTerms:shared.unresolvedObjectiveTerms,independentOpenEvidenceQuestions:shared.independentOpenEvidenceQuestions,sourceTruthOrObjectiveFulfillmentEstablished:false};
  }
  const visual=CVObjective.qualifiers(input.brief,{theme:{dark:/\b(dark|midnight)\b/i,light:/\b(light|bright)\b/i},density:{compact:/\b(compact|dense)\b/i,spacious:/\b(spacious|airy|minimal)\b/i},navigation:{side:/\b(sidebar|side navigation)\b/i,top:/\b(top navigation|tabs)\b/i}});
  if(visual.conflicts.length)unresolved.push({source:{text:input.brief,start:0,end:input.brief.length},reason:'Conflicting visual interface attributes',conflicts:visual.conflicts});
  const style={theme:visual.choose('theme','light'),density:visual.choose('density',appearance.inferredReferenceDensity||'balanced'),
   navigation:visual.choose('navigation',appearance.referenceNavigationHypothesis||(routes.length>3?'side':'top')),appearance,sourceAttributeConstraints:visual.requirements};
  const taskComposition=CVInteractionPlan.derive(entities,relations,routes,components,input.brief);
  routes.splice(0,routes.length,...taskComposition.routes);components.splice(0,components.length,...taskComposition.components);
  for(const u of taskComposition.unresolved)unresolved.push({reason:u.reason,entity:u.entity});
  const coverage=requirements.map(r=>({...r,derivedRouteIds:routes.filter(v=>v.entity===r.target).map(v=>v.id),derivedComponentIds:components.filter(v=>v.requirements.includes(r.id)||['entity','field','relationship'].includes(r.kind)&&routes.some(route=>route.id===v.route&&route.entity===r.target)).map(v=>v.id),intentionallyExcluded:r.kind==='excluded-operation'}));
  const presentation=CVSemanticPresentation.derive(input.brief,routes.map(r=>({id:r.id,label:r.label,aliases:r.role==='collection'?[entities.find(e=>e.id===r.entity)?.name]:[]})),relations.map(v=>({a:routes.find(r=>r.entity===v.from&&r.role==='collection')?.id,b:routes.find(r=>r.entity===v.to&&r.role==='collection')?.id,kind:'source-reference-dependency',source:v.source})).concat(taskComposition.workflowEdges.map(v=>({a:v.from,b:v.to,kind:v.kind,source:v.sourceRequirements}))));
  const rank=new Map(presentation.selectedPresentationOrder.map((id,i)=>[id,i]));routes.sort((a,b)=>rank.get(a.id)-rank.get(b.id));
  for(const u of presentation.unresolved)unresolved.push({reason:'Conflicting explicit workflow presentation order',source:u.sourceRelations});
  return{state:unresolved.length?'partially-interpreted':'interpreted',source:raw,originalObjective:input.brief,title:input.source.title||'Local interaction design',
   entities,relations,routes,components,requirements:coverage,unresolved,style,presentation,taskComposition,localOnly:true,externalEffectsAuthorized:false,sourceRecordsSynthesized:0};
 }
 return{compile,display,key};
})();
