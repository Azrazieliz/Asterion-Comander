//! Turn an actual native, source-grounded narrative into a coordinated editable
//! publication without fabricating a source document or changing the answer.
use super::*;
use std::collections::{BTreeMap,BTreeSet};
fn legacy_explicit_request(text:&str)->bool{
 let words=text.to_lowercase().split(|c:char|!c.is_alphabetic()).filter(|v|!v.is_empty()).map(str::to_owned).collect::<Vec<_>>();
 let creation=words.iter().take(6).any(|w|matches!(w.as_str(),"write"|"compose"|"draft"|"create"|"make"|"prepare"|"produce"|"develop"|"design"|"generate"|"outline"));
 let document=words.iter().any(|w|matches!(w.as_str(),"document"|"publication"|"presentation"|"deck"|"slides"|"handbook"|"booklet"|"report"|"guide"|"manual"|"essay"|"proposal"));
 creation&&document&&!words.windows(2).any(|v|matches!(v,[a,b]if matches!(a.as_str(),"no"|"without"|"avoid"|"not")&&matches!(b.as_str(),"document"|"publication"|"file"|"slides"|"report")))
}
fn qualified_request(s:&Interaction,grant:&Value,budget:&mut u64,deferred:&mut bool,c:&AtomicBool)->bool{
 let proposed=&s.objective_analysis["sourceObligationContract"];
 let contract=if proposed["schema"]=="asterion.control.original-objective-obligation-graph/1"&&proposed["originalObjective"]==s.text{proposed}else if let Some(contract)=super::source_requested_operation::cached_current_contract(s){contract}else{return legacy_explicit_request(&s.text);};
 if contract["originalObjective"]!=s.text||contract["originalSha256"]!=asterion_store::persistence::hash(s.text.as_bytes()){return false;}
 let token_work=contract["sourceTokens"].as_array().map_or(0,Vec::len)as u64;if token_work>*budget{*deferred=true;return false;}*budget-=token_work;let requested=control_language_structure::discourse::requested_content_clauses(contract);
 if requested.is_empty(){return false;}
 let allowed=requested.iter().filter(|r|r["negativeDirectiveSignal"]!=true).filter_map(|r|r["clauseId"].as_u64()).collect::<BTreeSet<_>>();
 let creates=["write","compose","draft","create","make","prepare","produce","develop","design","generate","outline"];
 let documents=["document","publication","presentation","deck","slides","handbook","booklet","report","guide","manual","essay","proposal"];
 let words=|v:&str|v.to_lowercase().split(|c:char|!c.is_alphabetic()).filter(|w|!w.is_empty()).map(str::to_owned).collect::<Vec<_>>();
 let direct=|r:&Value|r["role"].as_str().is_some_and(|v|matches!(v,"obj"|"iobj"|"object"|"nsubj:pass"));
 for row in &requested{if row["negativeDirectiveSignal"]==true{continue;}if words(row["originalPredicate"].as_str().unwrap_or("")).iter().any(|v|creates.contains(&v.as_str()))&&row["originalArgumentRoles"].as_array().into_iter().flatten().filter(|r|direct(r)).any(|r|words(r["originalText"].as_str().unwrap_or("")).iter().any(|v|documents.contains(&v.as_str()))){return true;}}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4;
 let cached=&s.discourse["actualNativeCurrentRequestLanguageSelection"];let explicit=s.language.split(['-','_']).next().unwrap_or("en");
 let language=if matches!(explicit,"auto"|"en")&&cached["actualOriginalRequestSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&cached["actualOriginalRequestSource"]==s.source{cached["actualCandidateSourceLanguage"].as_str().unwrap_or("en")}else if explicit=="auto"{"en"}else{explicit};
 let model=if language=="en"{control_language_structure::embedded::model(memory).ok()}else{control_language_structure::multilingual_pack::get(language,memory).ok().flatten().map(|p|&p.model)};
 let Some(model)=model.filter(|v|contract["sourceStructureRevision"]==v.revision)else{return false;};
 let ontology=json!([{"operationId":"compose-publication","anchorConcepts":creates.iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"v","sourceRole":"predicate"})).chain(documents.iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"n","sourceRole":"argument"}))).collect::<Vec<_>>()}]);
 let work=(contract["sourceTokens"].as_array().map_or(0,Vec::len)as u64).saturating_mul(16).saturating_add((creates.len()+documents.len())as u64*16);
 if work>*budget/4{*deferred=true;return false;}
 let reading=match control_language_structure::operation_grounding::acquire(model,&s.text,contract,&ontology,None,work,memory,c){Ok(v)=>v,Err(e)=>{if e.starts_with("E_RESOURCE"){*deferred=true;}return false;}};let Some(used)=reading["actualWorkThisGrant"].as_u64().filter(|v|*v<=work)else{return false;};*budget=budget.saturating_sub(used);
 for row in reading["actualNativeOperationReadings"].as_array().into_iter().flatten(){if row["actualOriginalNegativeDirective"]==true||row["originalClauseId"].as_u64().is_none_or(|id|!allowed.contains(&id)){continue;}for op in row["candidateOperations"].as_array().into_iter().flatten(){if op["operationId"]!="compose-publication"{continue;}let mut predicate=false;let mut target=false;for w in op["originalAcquiredRoleWitnesses"].as_array().into_iter().flatten(){if w["actualOriginalRoleAttachment"]=="competing-original-structural-role-head"||!(w["exactSourceConceptLabel"]==true||w["uniqueOriginalSourceSense"]==true){continue;}let role=w["actualSourceRole"].as_str().unwrap_or("");predicate|=role=="predicate";target|=matches!(role,"obj"|"iobj"|"object"|"nsubj:pass");}if predicate&&target{return true;}}}
 false
}
/// Address original native result fields by reference; many source answers
/// hold full image/document graphs. Do not copy all of them to author a
/// handful of exact paragraphs or to calculate the same source identity.
struct OriginalResult<'a>{fields:BTreeMap<&'static str,&'a Value>}
impl<'a> OriginalResult<'a>{
 fn new(s:&'a Interaction)->Self{Self{fields:BTreeMap::from([("answers",&s.answers),("meaning",&s.meaning),("plan",&s.plan),("capabilityPlans",&s.capability_plans)])}}
 fn pointer(&self,p:&str)->Option<&'a Value>{let path=p.strip_prefix('/')?;let (first,remainder)=path.split_once('/').map_or((path,None),|(a,b)|(a,Some(b)));let root=*self.fields.get(first)?;if let Some(tail)=remainder{root.pointer(&format!("/{tail}"))}else{Some(root)}}
 fn sha256(&self)->Option<String>{
  use sha2::{Digest,Sha256};use std::io::Write;
  struct HashWriter(Sha256);impl Write for HashWriter{fn write(&mut self,bytes:&[u8])->std::io::Result<usize>{self.0.update(bytes);Ok(bytes.len())}fn flush(&mut self)->std::io::Result<()>{Ok(())}}
  let mut writer=HashWriter(Sha256::new());serde_json::to_writer(&mut writer,&self.fields).ok()?;Some(format!("{:x}",writer.0.finalize()))
 }
}
fn trace(root:&OriginalResult<'_>,p:&str)->Option<Value>{Some(json!({"pointer":p,"originalValue":root.pointer(p)?}))}
fn sanitized_line(text:&str)->String{text.split_whitespace().collect::<Vec<_>>().join(" ")}

// Derive a reusable visual argument program from the independently closed
// native proof/claim graph. The original source claims remain unchanged; graph
// grouping is an explanatory design choice, not a causal or logical inference.
fn argument_visual_program(answer:&Value,memory:u64,working:&mut u64,c:&AtomicBool)->Option<Value>{
 let work=*working;
 let plan=&answer["argumentPlan"];
 if plan["schema"]!="asterion.control.native-semantic-argument-plan/1"||plan["sourceTruthNotAltered"]!=true{return None;}
 let claims=plan["claims"].as_array()?;
 let relations=plan["logicalAndRhetoricalEdges"].as_array()?;
 if claims.len()<3||relations.len()<2||super::super::engineering::resident_bytes(plan).ok()?.saturating_mul(4)>memory||claims.len().saturating_add(relations.len())as u64>work{return None;}
 *working=working.saturating_sub((claims.len()+relations.len())as u64);
 let mut nodes=Vec::new();let mut edges=Vec::new();
 for(i,claim)in claims.iter().enumerate(){if c.load(Ordering::Acquire){return None;}let label=claim["text"].as_str().filter(|v|!v.trim().is_empty()&&!v.contains('\0'))?;
  if !claim["atom"].is_object(){return None;}
  nodes.push(json!({"id":i,"exactOriginalClaimText":label,"originalClaimPointer":format!("/answers/argumentPlan/claims/{i}"),"originalAtom":claim["atom"],"actualProofPathSlots":claim["proofPath"].as_array().into_iter().flatten().filter_map(|v|v["slot"].as_u64()).collect::<Vec<_>>(),"actualOriginalEvidenceBeliefIds":claim["evidence"].as_array().into_iter().flatten().filter_map(|v|v["belief"].as_str()).collect::<Vec<_>>(),"nativeCausalTruthNotInferred":true}));
 }
 for(i,e)in relations.iter().enumerate(){if c.load(Ordering::Acquire){return None;}
  let(a,b)=(e["from"].as_u64()?as usize,e["to"].as_u64()?as usize); if a>=nodes.len()||b>=nodes.len()||a==b{return None;}
  let kind=e["kind"].as_str()?;
  let weight=match kind{"contradictory-source-polarity"=>4u64,"shared-verified-proof-dependency"=>3,"shared-proof-witness"=>2,"shared-topic-participant"=>1,_=>0};
  if weight==0{return None;}
  edges.push(json!({"id":i,"from":a,"to":b,"kind":kind,"originalRelationPointer":format!("/answers/argumentPlan/logicalAndRhetoricalEdges/{i}"),"actualOriginalRelation":e,"explanatoryGroupingWeight":weight,"causalDirectionNotInferred":true}));
 }
 if edges.len()<2{return None;}
 // Weighted undirected evidence affinity. Each cluster is a bounded visual
 // narrative group with exact source claim indices. Cross-cluster links are
 // consumed separately so no original relation silently disappears.
 let mut affinity=vec![BTreeMap::<usize,u64>::new();nodes.len()];
 for e in &edges{let a=e["from"].as_u64()?as usize;let b=e["to"].as_u64()?as usize;let w=e["explanatoryGroupingWeight"].as_u64()?;*affinity[a].entry(b).or_default()+=w;*affinity[b].entry(a).or_default()+=w;}
 let mut remaining=(0..nodes.len()).collect::<BTreeSet<_>>();let mut groups=Vec::<Vec<usize>>::new();

 // Maintain exact sparse incident weights as claims leave the ungrouped
 // inventory instead of allocating a quadratic dense graph or repeatedly
 // scanning all source relations for each panel.
 let mut incident=affinity.iter().map(|a|a.values().sum::<u64>()).collect::<Vec<_>>();
 let mut ranked=(0..nodes.len()).map(|i|(incident[i],std::cmp::Reverse(i))).collect::<BTreeSet<_>>();
 let remove=|n:usize,remaining:&mut BTreeSet<usize>,ranked:&mut BTreeSet<(u64,std::cmp::Reverse<usize>)>,incident:&mut [u64],working:&mut u64|->Option<()>{
  if !remaining.remove(&n){return None;}ranked.remove(&(incident[n],std::cmp::Reverse(n)));
  for(&other,&weight)in &affinity[n]{if *working==0{return None;}*working-=1;if remaining.contains(&other){ranked.remove(&(incident[other],std::cmp::Reverse(other)));incident[other]=incident[other].saturating_sub(weight);ranked.insert((incident[other],std::cmp::Reverse(other)));}}
  Some(())
 };
 while !remaining.is_empty(){
  if c.load(Ordering::Acquire)||*working==0{return None;}*working-=1;
  let (_,std::cmp::Reverse(seed))=*ranked.iter().next_back()?;
  remove(seed,&mut remaining,&mut ranked,&mut incident,working)?;
  let mut group=vec![seed];let mut neighbors=BTreeMap::<usize,u64>::new();
  // Six claims is the actual page matrix presentation capacity, not a
  // ceiling on the number of source claims or panels in the publication.
  loop{
    let last=*group.last()?;for(&other,&weight)in &affinity[last]{if *working==0{return None;}*working-=1;if remaining.contains(&other){*neighbors.entry(other).or_default()+=weight;}}
    if group.len()>=6{break;}
    let Some((&next,&score))=neighbors.iter().filter(|(i,_)|remaining.contains(*i)).max_by_key(|(i,w)|(**w,std::cmp::Reverse(**i)))else{break;};
    if score==0{break;}neighbors.remove(&next);remove(next,&mut remaining,&mut ranked,&mut incident,working)?;group.push(next);
  }
  groups.push(group);
 }
 // Disconnected isolated claims share a neutral continuation panel, not a
 // fabricated semantic connection.
 let mut compact=Vec::<Vec<usize>>::new();let mut isolated=Vec::new();for row in groups{if row.len()==1{isolated.extend(row);}else{compact.push(row);}}
 for chunk in isolated.chunks(6){compact.push(chunk.to_vec());}
 let mut group_of=vec![0usize;nodes.len()];for(i,group)in compact.iter().enumerate(){for &n in group{group_of[n]=i;}}
 let mut local=vec![Vec::<Value>::new();compact.len()];for e in &edges{let a=group_of[e["from"].as_u64()?as usize];let b=group_of[e["to"].as_u64()?as usize];if a==b{local[a].push(e["id"].clone());}}let panels=compact.iter().enumerate().map(|(i,g)|json!({"id":i,"sourceClaimIds":g,"localRelationIds":local[i],"sourceGroupingIsVisualExplanationNotNewClaim":true})).collect::<Vec<_>>();
 let bridges=edges.iter().filter(|e|group_of[e["from"].as_u64().unwrap()as usize]!=group_of[e["to"].as_u64().unwrap()as usize]).map(|e|json!({"relationId":e["id"],"firstPanel":group_of[e["from"].as_u64().unwrap()as usize],"secondPanel":group_of[e["to"].as_u64().unwrap()as usize],"actualOriginalRelationPointer":e["originalRelationPointer"]})).collect::<Vec<_>>();
 Some(json!({"schema":"asterion.control.native-argument-visual-program/1","originalObjective":plan["originalObjective"],"nodes":nodes,"edges":edges,"narrativePanels":panels,"crossPanelRelationLinks":bridges,"allOriginalArgumentClaimsAndEdgesRepresented":true,"actualNativeArgumentVisualResourceGrant":{"actualOriginalClaimCount":nodes.len(),"actualOriginalRelationCount":edges.len(),"actualGrantedWork":work,"actualConsumedGroupingWork":work.saturating_sub(*working),"actualGrantedMemoryBytes":memory,"intrinsicPermanentClaimCountCeiling":false},"visualGroupingIsExplanatoryNotInferredMeaning":true,"causalRelationsInferred":false,"actualRenderingEstablished":false,"externalEffectsAuthorized":false}))
}
fn derive(s:&Interaction,grant:&Value,budget:u64,c:&AtomicBool,blocker:&mut Value)->Option<(Value,u64)>{
 if !matches!(s.phase.as_str(),"done"|"semantic-publication")||s.answers["nativePublication"].is_object()||s.answers["candidate"]["actualDocumentSourceCreated"]==true||budget==0{return None;}
 let verified=s.answers["status"]=="source-grounded-long-form-synthesis"&&s.answers["actualEvidenceClosureVerified"]==true&&s.answers["allHypothesesMarkedConditional"]==true;
 let source_content=s.answers["actualPublicationContentBasis"]["originalNativeResponseTraceVerified"]==true;
 if !verified&&!source_content{return None;}
 let sections=s.answers["sections"].as_array().filter(|v|!v.is_empty())?;
 let held=super::interaction_admission_extent(s).ok()?.saturating_mul(8);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20).checked_sub(held)?;
 let copy_capacity=(memory/512).min(budget.saturating_mul(8));let block_capacity=(memory/16_384).min(budget);
 let mut roots=BTreeSet::<String>::new();roots.insert(s.source.clone());let mut trace_rows=Vec::<Value>::new();let mut blocks=Vec::<Value>::new();let mut copy=String::new();
 let original=OriginalResult::new(s);
 let mut append=|pointer:String,display:String,kind:&str|->Option<()>{if display.trim().is_empty()||display.contains('\0')||copy.len().saturating_add(display.len()).saturating_add(1)as u64>copy_capacity||blocks.len()as u64>=block_capacity{return None;}
  if !copy.is_empty(){copy.push('\n');}let start=copy.len();copy.push_str(&display);let end=copy.len();trace_rows.push(trace(&original,&pointer)?);blocks.push(json!({"kind":kind,"copyByteSpan":[start,end],"copyText":display,"answerPointer":pointer}));Some(())};
 for (i,section) in sections.iter().enumerate(){if c.load(Ordering::Acquire){return None;}let title=section["title"].as_str().filter(|v|!v.trim().is_empty())?;append(format!("/answers/sections/{i}/title"),format!("## {}",sanitized_line(title)),"derived-native-section-title")?;
  for(j,p)in section["paragraphs"].as_array()?.iter().enumerate(){let text=p.as_str()?;append(format!("/answers/sections/{i}/paragraphs/{j}"),sanitized_line(text),"native-argument-paragraph")?;}
 }
 drop(append);
 if copy.is_empty()||blocks.len()!=trace_rows.len(){return None;}
 // Recheck each authored paragraph against its exact original semantic result;
 // normalization is whitespace only, never interpretation of new claims.
 for b in &blocks{let span=b["copyByteSpan"].as_array()?;let(actual_start,actual_end)=(span.first()?.as_u64()?as usize,span.get(1)?.as_u64()?as usize);let actual=copy.get(actual_start..actual_end)?;let original_text=original.pointer(b["answerPointer"].as_str()?)?.as_str()?;let expected=if b["kind"]=="derived-native-section-title"{format!("## {}",sanitized_line(original_text))}else{sanitized_line(original_text)};if actual!=expected||b["copyText"]!=actual{return None;}}
 let mut pending=vec![&s.answers["argumentPlan"]];let prep_work=(copy.len()as u64/64).saturating_add(blocks.len()as u64).saturating_add(trace_rows.len()as u64);let mut source_work=budget.checked_sub(prep_work)?;
 while let Some(v)=pending.pop(){if source_work==0||c.load(Ordering::Acquire){return None;}source_work-=1;match v{
 Value::Object(o)=>for(k,v)in o{if matches!(k.as_str(),"sourceRoots"|"sources"|"supportSources"|"constraintSources"|"actualObservationRoots"){roots.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}else if matches!(k.as_str(),"source"|"originalSource"|"sourceRoot"){if let Some(x)=v.as_str(){roots.insert(x.to_owned());}}else{pending.push(v);}},
 Value::Array(a)=>pending.extend(a),_=>{}
 }}
 // The common source-contribution ledger may carry an attributed
 // document proof after multiple independently resolved scopes. Its source
 // byte identities must survive authoring, even without an argument plan.
 let refs=s.evidence.explanatory_document_refs().ok()?;
 for a in super::objective_executive::evidence_contributions(s){
  if c.load(Ordering::Acquire){return None;}
  let research=&a["synthesis"]["body"];
  if research["schema"]=="asterion.control.original-source-research-synthesis/1"&&a["synthesis"]["digest"]==asterion_store::persistence::hash(research.to_string().as_bytes()){
    for r in research["exactOriginalPassages"].as_array().into_iter().flatten(){
      if source_work==0||c.load(Ordering::Acquire){return None;}source_work-=1;let source=&r["source"];let raw=r["originalSpan"].as_str()?;
      let Some(start)=r["sourceSpan"][0].as_u64().and_then(|n|usize::try_from(n).ok())else{continue;};let Some(end)=r["sourceSpan"][1].as_u64().and_then(|n|usize::try_from(n).ok())else{continue;};
      if refs.iter().any(|(id,pin,scope,text)|source["sourceId"]==*id&&source["sourceSha256"]==*pin&&source["sourceScopeDigest"]==scope.as_str()&&text.get(start..end)==Some(raw)&&r["originalSpanSha256"]==asterion_store::persistence::hash(raw.as_bytes())){if let Some(id)=source["sourceId"].as_str(){roots.insert(id.to_owned());}}
    }
    if research["actualTypedFieldWitnesses"].as_array().is_some_and(|v|!v.is_empty()){
      let (original,scopes)=super::autonomous_goal_dialogue::actual_original_observations(s).ok()?;
      for source in original.as_array().into_iter().flatten(){let Some(raw)=source["sourceJson"].as_str()else{continue;};let Some(id)=source["sourceId"].as_str()else{continue;};let pin=&source["sourceSha256"];let scope=&source["sourceScopeDigest"];
        let fields=research["actualTypedFieldWitnesses"].as_array().into_iter().flatten().filter(|r|r["source"]["sourceId"]==id&&r["source"]["sourceSha256"]==*pin).collect::<Vec<_>>();if fields.is_empty(){continue;}
        let cost=(raw.len()as u64).div_ceil(64).saturating_add(fields.len()as u64);if cost>source_work||c.load(Ordering::Acquire){return None;}source_work-=cost;
        if source["originalSourceSelected"]!=true||source["externalEffectsAuthorized"]!=false||pin!=&json!(asterion_store::persistence::hash(raw.as_bytes()))||!scopes.as_array().into_iter().flatten().any(|r|r["sourceId"]==id&&r["scopeDigest"]==*scope&&r["ownerSelected"]==true&&r["externalEffectsAuthorized"]==false){continue;}
        let Ok(parsed)=serde_json::from_str::<Value>(raw)else{continue;};if fields.iter().any(|r|r["fieldPath"].as_str().and_then(|p|parsed.pointer(p)).is_some_and(|v|r["actualObservedValue"]==*v&&r["valueDigest"]==asterion_store::persistence::hash(v.to_string().as_bytes()))){roots.insert(id.to_owned());}
      }
    }
  }
  let pins=&a["actualOriginalDocumentNativeQueryProof"]["actualOriginalSourcePins"];
  for (root,pin) in pins.as_object().into_iter().flatten(){
   if source_work==0{return None;}source_work-=1;
   if refs.iter().any(|(r,h,scope,_)|*r==root.as_str()&&pin[0]==*h&&pin[1]==scope.as_str()){roots.insert(root.to_owned());}
  }
 }
 drop(refs);
 let visual=&s.answers["visualAugmentation"];let visual_valid=visual["actualAnswerTraceIndependentlyRechecked"]==true&&visual["sourceRoot"]==s.source&&visual["sourceWorldTruthInferred"]==false&&visual["sourceTrace"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|v|v["pointer"].as_str().and_then(|p|original.pointer(p)).is_some_and(|a|*a==v["originalValue"])));
 let representation=if visual_valid{json!({"representation":visual["selectedRepresentation"],"sourceTrace":visual["sourceTrace"],"actualSourceTraceVerified":true,"sourceWorldTruthInferred":false})}else{Value::Null};
 let argument_visual=argument_visual_program(&s.answers,memory/4,&mut source_work,c);
 let original_answer_digest=original.sha256()?;let lineage=json!({"schema":"asterion.control.semantic-publication-lineage/1","sourceRoot":s.source,"sourceRoots":roots,"originalObjective":s.text,"originalObjectiveSha256":crate::voice::scorer::sha256(s.text.as_bytes()),"originalAnswerSha256":original_answer_digest,"reportDigest":s.answers["reportDigest"],"sourceCopy":copy,"sourceTrace":trace_rows,"copyBlocks":blocks,"coordinatedVisualSemantics":representation,"coordinatedArgumentVisualProgram":argument_visual,"actualSourceTraceVerified":true,"allNativeSectionsPreserved":true,"actualEvidenceClosureVerified":verified,"actualOriginalContentScope":if verified{"verified-native-synthesis"}else{"native-source-proof-derived-draft"},"worldTruthEstablished":false,"originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
 let lineage_memory=super::super::engineering::resident_bytes(&lineage).ok()?.saturating_mul(64);if lineage_memory>memory{*blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(lineage_memory),"actualNativePublicationLineageRetained":true});return None;}
 let title=s.text.chars().take(150).collect::<String>();let mut child=grant.clone();child["memoryBytes"]=json!(memory);child["work"]=json!(source_work);let request=json!({"objective":s.text,"originalRequest":s.text,"sourceRoot":s.source,"source":{"kind":"editorial-publication","title":title,"prose":copy},"grant":child});
 let features=["warm palette","cool palette","dark background","light background","compact design","spacious design","serif typography","sans-serif typography","angular forms","smooth forms","restrained forms","expressive forms"].iter().map(|v|v.to_string()).collect::<Vec<_>>();let mut author=super::dialogue::author_visual_nominal_orders(s,&features);author["actualSourceAppearanceBasis"]=super::semantic_scene_creation::appearance_basis(s);author["visualMechanismCompetence"]=super::visual_render_review::competence_hint(s,&copy,&s.text);let candidate=match super::super::engineering::visual_document::compose_semantic_publication(&request,c,&lineage,&author){Ok(v)=>v,Err(error)=>{*blocker=json!({"kind":"publication-source","detail":error,"actualDocumentSourceCreated":false});return None;}};if candidate["state"]=="suspended"{*blocker=candidate["blocker"].clone();return None;}let work=candidate["workspaceWorkCharged"].as_u64()?;
 if work>source_work||candidate["actualDocumentSourceCreated"]!=true||candidate["sourceRoot"]!=s.source||candidate["actualVisualRenderedInThisRequest"]!=false||candidate["externalEffectsAuthorized"]!=false{return None;}
 Some((json!({"schema":"asterion.control.native-conversation-publication/1","sourceRoot":s.source,"originalObjectiveSha256":lineage["originalObjectiveSha256"],"sourceTrace":trace_rows,"reportDigest":s.answers["reportDigest"],"sourceCopy":copy,"copyBlocks":blocks,"coordinatedVisualSemantics":representation,"coordinatedArgumentVisualProgram":argument_visual,"candidate":candidate,"sourceAnswerPreserved":true,"actualSourceTraceVerified":true,"allNativeSectionsPreserved":true,"originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}),work.saturating_add(budget.saturating_sub(source_work))))
}
/// Native authored source sections are directly copied from actual
/// source-bound response evidence when no independently synthesized long
/// form already exists. This creates a draft, not a new factual assertion.
fn publication_evidence(a:&Value)->bool{
 super::objective_executive::actual_research_source_evidence(a)||a["actualOriginalDocumentNativeQueryProof"]["actualAttributedQueryProofEstablished"]==true||
 a["actualOriginalSourceObligationOutcomeLedger"]["actualOriginalSourceObligationOutcomes"].as_array().is_some_and(|r|r.iter().any(|o|o["originalEvidenceDigests"].as_array().is_some_and(|v|!v.is_empty())))||
 a["actualOriginalPassages"].as_array().is_some_and(|v|!v.is_empty())||a["argumentPlan"]["claims"].as_array().is_some_and(|v|!v.is_empty())||a["formalEntailment"].is_object()
}
fn publication_span(text:&str,v:&Value)->Option<[usize;2]>{let a=usize::try_from(v[0].as_u64()?).ok()?;let b=usize::try_from(v[1].as_u64()?).ok()?;(a<b&&text.get(a..b).is_some()).then_some([a,b])}
/// Layout follows the actual separately interpreted and evidenced source
/// objectives rather than a single heading containing the owner's prompt.
/// Every paragraph remains the exact native surface of its original scope.
/// This is a draft organization, not independent validation of its claims.
fn scoped_publication_content(s:&Interaction)->Result<(Vec<Value>,Vec<Value>),String>{
 let hash=|v:&str|asterion_store::persistence::hash(v.as_bytes());
 type Group=Vec<(String,Value)>;
 let mut groups=BTreeMap::<[usize;2],Group>::new();
 let mut pending=vec![(&s.answers,[0,s.text.len()])];
 while let Some((a,[base,end]))=pending.pop(){
    let Some(local)=s.text.get(base..end)else{continue;};
    let ledger=&a["actualOriginalSourceObligationOutcomeLedger"];
    let rows=&a["actualNativeUnifiedSceneOrdinaryReasoning"]["actualIndependentSourceObligationAnswers"];
    if ledger["schema"]=="asterion.control.native-original-source-obligation-outcomes/1"&&ledger["actualOriginalObjectiveSource"]==s.source&&ledger["actualOriginalObjectiveSha256"]==hash(local){
        for o in ledger["actualOriginalSourceObligationOutcomes"].as_array().into_iter().flatten(){
            if !matches!(o["state"].as_str(),Some("fulfilled"|"conditional"))||o["originalEvidenceDigests"].as_array().is_none_or(|v|v.is_empty()){continue;}
            let Some([start,stop])=publication_span(local,&o["originalSpan"])else{continue;};let raw=&local[start..stop];
            if o["originalClauseSha256"]!=hash(raw){continue;}
            for index in o["proofRowIndices"].as_array().into_iter().flatten().filter_map(Value::as_u64).filter_map(|n|usize::try_from(n).ok()){
                let Some(row)=rows.as_array().and_then(|r|r.get(index))else{continue;};
                if publication_span(local,&row["actualOriginalObjectiveSpan"])!=Some([start,stop])||row["actualOriginalObjectiveClause"]!=raw||row["actualOriginalObjectiveClauseSha256"]!=hash(raw)||!matches!(row["actualSourceObligationState"].as_str(),Some("source-qualified"|"conditional-source-joint-binding"|"conditional-source-contextual-explanation"|"conditional-source-counterfactual"|"conditional-common-native-source-proof")){continue;}
                let Some(text)=row["answerText"].as_str().filter(|v|!v.trim().is_empty())else{continue;};
                groups.entry([base+start,base+stop]).or_default().push((text.to_owned(),json!({"actualOriginalScope":[base+start,base+stop],"actualOriginalClauseSha256":hash(raw),"actualExactNativeParagraphSha256":hash(text),"actualSourceOutcomeState":o["state"],"actualOriginalEvidenceDigests":o["originalEvidenceDigests"],"actualOriginalProducerRowDigest":digest("control.publication.native-source-row",row)?,"sourceTruthIndependentlyEstablished":false})));
            }
        }
    }
    for field in ["actualOriginalScopedContributions","actualPriorOriginalSourceContributions","originalWholeObjectiveContribution","actualPriorObjectiveContribution"]{
        let value=&a[field];let branches:Vec<&Value>=if let Some(v)=value.as_array(){v.iter().collect()}else if value.is_object(){vec![value]}else{vec![]};
        for branch in branches{
            let scope=if branch["originalScope"].is_null(){Some([0,s.text.len()])}else{publication_span(&s.text,&branch["originalScope"])};
            let Some([start,stop])=scope else{continue;};let raw=&s.text[start..stop];
            if branch["actualOriginalSource"]!=s.source||branch["actualOriginalScopeSha256"]!=hash(raw)||!branch["answers"].is_object(){continue;}
            pending.push((&branch["answers"],[start,stop]));
            if [start,stop]==[0,s.text.len()]||branch["actualLocalProofComplete"]!=true&&!publication_evidence(&branch["answers"]){continue;}
            for (i,response) in branch["responses"].as_array().into_iter().flatten().enumerate(){
                let Some(text)=response["text"].as_str().filter(|v|!v.trim().is_empty())else{continue;};let pin=digest("control.publication.original-scoped-result",&branch["answers"])?;
                groups.entry([start,stop]).or_default().push((text.to_owned(),json!({"actualOriginalScope":[start,stop],"actualOriginalClauseSha256":hash(raw),"actualExactNativeParagraphSha256":hash(text),"actualNativeResponseOrdinal":i,"actualOriginalScopeResultDigest":pin,"actualSourceOutcomeState":if branch["actualLocalProofComplete"]==true{"fulfilled-source-scope"}else{"conditional-source-scope"}})));
            }
        }
    }
 }
 let mut sections=Vec::new();let mut trace=Vec::new();let mut seen=BTreeSet::new();
 for ([start,end],rows) in groups{
    let raw=&s.text[start..end];let mut paragraphs=Vec::new();let mut items=Vec::new();
    for (text,proof) in rows{if seen.insert(([start,end],hash(&text))){paragraphs.push(json!(text));items.push(proof);}}
    if !paragraphs.is_empty(){let index=sections.len();sections.push(json!({"title":raw,"paragraphs":paragraphs}));trace.push(json!({"sectionOrdinal":index,"actualOriginalTitleScope":[start,end],"actualOriginalTitleSha256":hash(raw),"actualOriginalParagraphWitnesses":items}));}
 }
 Ok((sections,trace))
}
/// Re-author the actual native research response from its exact UTF-8
/// delivered proof/evidence surfaces. Keep separately requested facets in
/// distinct editable sections; preserve unmatched context, contrary and
/// unresolved evidence, and any actual subsequent native reasoning as
/// exact text. Never reconstruct missing paragraphs from a prompt template.
fn research_publication_content(s:&Interaction)->Result<Option<(Vec<Value>,Vec<Value>,usize)>,String>{
 let body=&s.answers["synthesis"]["body"];let receipt=&body["actualNativeResearchPresentation"];
 let sha=|v:&str|asterion_store::persistence::hash(v.as_bytes());
 if body["schema"]!="asterion.control.original-source-research-synthesis/1"||body["originalObjectiveSource"]!=s.source||body["originalObjective"]!=s.text||s.answers["synthesis"]["digest"]!=sha(&body.to_string()){return Ok(None);}
 let Some(n)=receipt["actualPresentationBytes"].as_u64().and_then(|v|usize::try_from(v).ok())else{return Ok(None);};
 let Some(surfaces)=receipt["actualExactDeliveredSourceSurfaces"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};
 let matches=s.responses.iter().enumerate().filter_map(|(i,r)|r["text"].as_str().filter(|text|r["basis"]=="same-native-renewable-original-source-synthesis"&&text.get(..n).is_some_and(|p|receipt["actualOriginalResearchPresentationSha256"]==sha(p))).map(|text|(i,text))).collect::<Vec<_>>();
 let [(ordinal,text)]=matches.as_slice()else{return Ok(None);};let ordinal=*ordinal;let text=*text;
 let facets=body["candidateObjectiveFacetCoverage"].as_array().into_iter().flatten().filter_map(|r|Some((r["facetId"].as_str()?,r["originalFacet"].as_str()?))).collect::<Vec<_>>();
 let context_title=match s.language.as_str(){"fr"=>"Contexte et limites des sources","de"=>"Quellenkontext und Grenzen","ja"=>"資料の背景と限界",_=>"Source context and limits"};
 let reason_title=match s.language.as_str(){"fr"=>"Raisonnement conditionnel et preuves opposées","de"=>"Bedingte Argumente und Gegenbelege","ja"=>"条件付き推論と反証",_=>"Conditional reasoning and contrary evidence"};
 let mut sections=Vec::<Value>::new();let mut indices=BTreeMap::<String,usize>::new();let mut trace=Vec::<Value>::new();
 let mut push=|a:usize,b:usize,surface:Option<&Value>|->Result<bool,String>{
    let Some(raw)=text.get(a..b)else{return Ok(false);};if raw.trim().is_empty(){return Ok(true);}
    let identity=surface.and_then(|r|r["surfaceIdentity"].as_str()).unwrap_or("");
    let facet=identity.strip_prefix("facet:").or_else(||identity.strip_prefix("gap:").and_then(|v|v.parse::<usize>().ok()).and_then(|i|body["nextResearchObjectives"].as_array().and_then(|v|v.get(i))).and_then(|v|v["facetId"].as_str())).or_else(||surface.and_then(|r|r["actualCandidateOriginalFacetIds"].as_array()).and_then(|ids|facets.iter().find(|(id,_)|ids.iter().any(|v|v==*id)).map(|(id,_)|*id)));
    let named=facet.and_then(|id|facets.iter().find(|(candidate,_)|*candidate==id).copied());
    let (key,title)=if let Some((id,label))=named{(format!("facet:{id}"),label)}else if surface.is_some(){("native-reasoning".into(),reason_title)}else{("source-context".into(),context_title)};
    let section=if let Some(i)=indices.get(&key){*i}else{let i=sections.len();indices.insert(key,i);sections.push(json!({"title":title,"paragraphs":[]}));i};
    let heading=identity.starts_with("facet:")&&raw.trim()==title.trim();let mut paragraph=None;
    if !heading{let p=sections[section]["paragraphs"].as_array_mut().ok_or("E_STATE: source research publication section")?;paragraph=Some(p.len());p.push(json!(raw));}
    trace.push(json!({"sectionOrdinal":section,"paragraphOrdinal":paragraph,"responseOrdinal":ordinal,"exactOriginalResponseByteSpan":[a,b],"actualExactNativeParagraphSha256":sha(raw),"actualResearchSourceSurfaceIdentity":identity,"actualOriginalCandidateFacetIds":surface.map(|v|&v["actualCandidateOriginalFacetIds"]),"actualExactOriginalHeadingProjection":heading,"actualResponseTextReusedWithoutNewClaim":true,"sourceTruthIndependentlyEstablished":false}));Ok(true)
 };
 let mut previous=0usize;for surface in surfaces{
    let Some([a,b])=publication_span(text,&surface["exactDeliveredAnswerByteSpan"])else{return Ok(None);};
    if a<previous||b>n||surface["actualSurfaceSha256"]!=sha(&text[a..b]){return Ok(None);}
    if !push(previous,a,None)?||!push(a,b,Some(surface))?{return Ok(None);}previous=b;
 }
 if !push(previous,text.len(),None)?{return Ok(None);}drop(push);
 if sections.is_empty(){return Ok(None);}Ok(Some((sections,trace,ordinal)))
}
fn prepare_source_content(s:&mut Interaction)->Result<bool,String>{
    if s.answers["sections"].as_array().is_some_and(|v|!v.is_empty())&&s.answers["actualEvidenceClosureVerified"]==true{return Ok(true);}
    let actual=super::objective_executive::local_proof_complete(s)||super::objective_executive::evidence_contributions(s).into_iter().any(publication_evidence);
    if !actual{return Ok(false);}
    let(mut sections,mut scope_trace)=scoped_publication_content(s)?;let mut proof_sections=!scope_trace.is_empty();
    let mut represented_research=None;
    if let Some((research,trace,ordinal))=research_publication_content(s)?{sections=research;scope_trace=trace;represented_research=Some(ordinal);proof_sections=false;}
    let mut paragraphs=Vec::new();let mut original=Vec::new();let already=sections.iter().flat_map(|r|r["paragraphs"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>();
    for (i,row)in s.responses.iter().enumerate(){if let Some(text)=row["text"].as_str().filter(|v|!v.trim().is_empty()){
        original.push(json!({"responseOrdinal":i,"exactTextSha256":asterion_store::persistence::hash(text.as_bytes()),"actualOriginalText":text,"originalNativeResponseBasis":row["basis"]}));
        if represented_research!=Some(i)&&(sections.is_empty()||!already.contains(text)){paragraphs.push(json!(text));}
    }}
    let mut complete=Vec::new();
    if !paragraphs.is_empty(){
        let heading=match s.language.as_str(){"fr"=>"Synthèse et contexte des sources","de"=>"Zusammenfassung und Quellenkontext","ja"=>"概要と情報源の背景",_=>"Summary and source context"};
        complete.push(json!({"title":heading,"paragraphs":paragraphs}));
        for row in &mut scope_trace{if let Some(index)=row["sectionOrdinal"].as_u64(){row["sectionOrdinal"]=json!(index.saturating_add(1));}}
    }
    complete.append(&mut sections);
    if complete.is_empty(){return Ok(false);}
    let proof=digest("control.publication-original-native-content-evidence",&s.answers)?;
    let report=digest("control.publication-exact-original-draft-content",&json!([s.source,s.text,complete,proof,scope_trace]))?;
    s.answers["sections"]=json!(complete);s.answers["reportDigest"]=json!(report);
    s.answers["actualPublicationContentBasis"]=json!({"actualOriginalNativeAnswerEvidenceDigest":proof,"originalNativeResponseTraceVerified":true,"exactOriginalResponseTrace":original,"actualOriginalScopeSectionWitnesses":scope_trace,"actualOriginalScopeSectionsFromNativeProofRatherThanPromptTemplate":proof_sections,"actualExactResearchResponseEditorialProjection":represented_research.is_some(),"actualDraftScopeNotIndependentObjectiveFulfillment":true,"externalEffectsAuthorized":false});
    Ok(true)
}
fn extent(sections:&[Value])->Option<(u64,u64)>{
    let mut bytes=0u64;let mut blocks=0u64;for s in sections{bytes=bytes.checked_add(s["title"].as_str()?.len()as u64)?;blocks=blocks.checked_add(1)?;for p in s["paragraphs"].as_array()?{bytes=bytes.checked_add(p.as_str()?.len()as u64)?;blocks=blocks.checked_add(1)?;}}Some((bytes,blocks))
}
fn base64(bytes:&[u8])->String{const A:&[u8;64]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";let mut out=String::with_capacity(bytes.len().div_ceil(3)*4);for b in bytes.chunks(3){let x=b[0]as u32;let y=b.get(1).copied().unwrap_or(0)as u32;let z=b.get(2).copied().unwrap_or(0)as u32;let v=(x<<16)|(y<<8)|z;out.push(A[((v>>18)&63)as usize]as char);out.push(A[((v>>12)&63)as usize]as char);out.push(if b.len()>1{A[((v>>6)&63)as usize]as char}else{'='});out.push(if b.len()>2{A[(v&63)as usize]as char}else{'='});}out}
fn editable_source(s:&Interaction)->Result<(Vec<Value>,Vec<String>),String>{
    let sections=s.answers["sections"].as_array().ok_or("E_EVIDENCE: exact native authored sections")?;
    let publication=&s.answers["nativePublication"];let trace=publication["sourceTrace"].as_array().ok_or("E_EVIDENCE: exact native publication trace")?;let mut blocks=Vec::new();let mut expected=Vec::new();let mut traced=0usize;
    for(i,section)in sections.iter().enumerate(){let title=section["title"].as_str().ok_or("E_EVIDENCE: original authored heading")?;
        let pointer=format!("/answers/sections/{i}/title");let witness=trace.get(traced).ok_or("E_EVIDENCE: missing original heading trace")?;
        if witness["pointer"]!=pointer||witness["originalValue"]!=title{return Err("E_INTEGRITY: original native heading changed".into());}traced+=1;
        let title=sanitized_line(title);expected.push(title.clone());blocks.push(json!({"kind":"heading","level":1,"text":title}));
        for(j,p)in section["paragraphs"].as_array().ok_or("E_EVIDENCE: original authored paragraphs")?.iter().enumerate(){
            let raw=p.as_str().ok_or("E_EVIDENCE: original native paragraph")?;let pointer=format!("/answers/sections/{i}/paragraphs/{j}");let witness=trace.get(traced).ok_or("E_EVIDENCE: missing original paragraph trace")?;
            if witness["pointer"]!=pointer||witness["originalValue"]!=raw{return Err("E_INTEGRITY: original native paragraph changed".into());}traced+=1;
            let text=sanitized_line(raw);expected.push(text.clone());blocks.push(json!({"kind":"paragraph","text":text}));
        }
    }
    if traced!=trace.len(){return Err("E_INTEGRITY: original publication coverage".into());}
    Ok((blocks,expected))
}
fn editable_docx(s:&Interaction,blocks:Vec<Value>,expected:Vec<String>,grant:&Value,c:&AtomicBool)->Result<(Value,u64),String>{
    let (text_bytes,paragraph_count,xml_extent)=super::super::integration_report::block_extent(&blocks);
    let memory=grant["memoryBytes"].as_u64().unwrap_or(0).saturating_sub(super::interaction_admission_extent(s)?.saturating_mul(8));
    let work=grant["work"].as_u64().unwrap_or(0);if xml_extent.saturating_mul(12)>memory{return Err(format!("E_RESOURCE: native draft DOCX requires {} additional bytes",xml_extent.saturating_mul(12)));}
    let mut budget=asterion_store::owned_inference::Budget::new(memory,work);
    let codec=json!({"schema":"asterion.codec/1","format":"docx","input":"document","maximumTextBytes":text_bytes.max(1),"maximumParagraphs":paragraph_count.max(1),"maximumOutputBytes":xml_extent.max(1)});
    let encoded=asterion_store::owned_codec::encode(&codec,&json!({"document":{"schema":"asterion.document/1","blocks":blocks}}),&mut budget,c).map_err(|e|e.to_string())?;
    let raw=encoded["bytes"]["nativeBytes"].as_array().ok_or("E_INTEGRITY: native conventional document bytes")?;
    let bytes=raw.iter().map(|b|b.as_u64().and_then(|n|u8::try_from(n).ok()).ok_or("E_INTEGRITY: native conventional document byte")).collect::<Result<Vec<_>,_>>()?;
    let pin=asterion_store::persistence::hash(&bytes);if encoded["sha256"]!=pin||encoded["mime"]!="application/vnd.openxmlformats-officedocument.wordprocessingml.document"{return Err("E_INTEGRITY: native conventional document package identity".into());}
    budget.charge(bytes.len()as u64,c).map_err(|e|e.to_string())?;
    Ok((json!({"filename":"native-report-draft.docx","mime":encoded["mime"],"encoding":"base64","byteLength":bytes.len(),"sha256":pin,"bytes":base64(&bytes),"expectedParagraphs":expected,"actualOriginalTraceVerified":true,"publicationAuthorized":false}),budget.work))
}
/// The explicitly selected focused edition can first use the same common
/// original-source understanding process as an ordinary research question.
/// Qualification is the existing native publication intent, not a second
/// unrelated route or authority to publish externally.
pub(super) fn qualified_selected_focus(s:&mut Interaction,grant:&Value,c:&AtomicBool)->bool{
 let mut available=grant["work"].as_u64().unwrap_or(0)/4;let initial=available;let mut deferred=false;
 let qualified=qualified_request(s,grant,&mut available,&mut deferred,c);let used=initial.saturating_sub(available);
 if used>0{experience(s,"native-publication-source-request",used,None,Value::Null);}qualified
}
/// Source publication is an actual remaining objective stage, not a
/// terminal observer whose success can be confused with completed research.
pub(super) fn schedule(s:&mut Interaction,grant:&Value,budget:u64,c:&AtomicBool)->Result<bool,String>{
    if s.phase!="done"||s.answers["nativePublicationWork"].is_object()||s.answers["candidate"]["actualDocumentSourceCreated"]==true{return Ok(false);}
    let mut available=budget;let mut deferred=false;let qualified=qualified_request(s,grant,&mut available,&mut deferred,c);
    let used=budget.saturating_sub(available);if used>0{experience(s,"native-publication-source-request",used,None,Value::Null);}
    if !qualified{
        let potential=legacy_explicit_request(&s.text)||s.answers["sections"].as_array().is_some_and(|v|!v.is_empty());
        if deferred&&potential{
            s.answers["nativePublicationWork"]=json!({"state":"review-native-publication-intent","originalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalReportDigest":s.answers["reportDigest"],"actualArtifactRequestRetained":false,"externalEffectsAuthorized":false});
            s.phase="semantic-publication".into();s.blocker=Value::Null;return Ok(true);
        }return Ok(false);
    }
    admit_publication(s)
}
fn admit_publication(s:&mut Interaction)->Result<bool,String>{
    if !prepare_source_content(s)?{
        s.answers["nativePublicationWork"]=json!({"state":"unresolved","actualArtifactRequestRetained":true,"reason":"no-qualified-original-content-to-author","actualDocumentSourceCreated":false,"externalEffectsAuthorized":false});
        return Ok(false);
    }
    s.answers["nativePublicationWork"]=json!({"state":"native-layout-source","originalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalReportDigest":s.answers["reportDigest"],"actualArtifactRequestRetained":true,"externalEffectsAuthorized":false});
    s.phase="semantic-publication".into();s.blocker=Value::Null;Ok(true)
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
    let work=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let state=s.answers["nativePublicationWork"]["state"].as_str().unwrap_or("").to_owned();
    if s.answers["nativePublicationWork"]["originalObjectiveSha256"]!=asterion_store::persistence::hash(s.text.as_bytes())||s.answers["nativePublicationWork"]["actualOriginalReportDigest"]!=s.answers["reportDigest"]{return Err("E_REVISION: original native publication objective changed".into());}
    if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source publication".into());}
    if state=="selected-source-focused-fallback"{
        // The independently interpreted source search was unable to admit
        // useful content. A source excerpt edition remains available as
        // the explicitly narrower result, never as a fabricated synthesis.
        if super::visual_output_dialogue::fallback_selected_source_publication(s,grant,c)?{
            if s.phase=="semantic-publication"&&s.blocker["kind"]=="selected-source-publication-extent"{s.answers["nativePublicationWork"]["state"]=json!("unresolved");s.answers["nativePublicationWork"]["actualOriginalSourceFallbackBlocker"]=s.blocker.clone();s.phase="done".into();}return Ok(());
        }
        s.answers["nativePublicationWork"]["state"]=json!("unresolved");s.answers["nativePublicationWork"]["reason"]=json!("selected original material cannot presently be authored within the actual source and resource scope");s.phase="done".into();return Ok(());
    }
    if state=="review-native-publication-intent"{
        let mut available=work;let mut deferred=false;let qualified=qualified_request(s,grant,&mut available,&mut deferred,c);
        let used=work.saturating_sub(available);if used>0{experience(s,"native-publication-source-request",used,None,Value::Null);}
        if qualified{let _=admit_publication(s)?;if s.answers["nativePublicationWork"]["state"]=="unresolved"{s.phase="done".into();}return Ok(());}
        if deferred{s.blocker=json!({"kind":"renewable-work-grant","actualOriginalPublicationIntentNotYetResolved":true,"minimumWork":work.saturating_mul(2).max(64)});return Ok(());}
        s.answers.as_object_mut().map(|a|a.remove("nativePublicationWork"));s.phase="done".into();s.blocker=Value::Null;return Ok(());
    }
    if state=="native-layout-source"{
        let sections=s.answers["sections"].as_array().ok_or("E_STATE: actual source publication sections")?;let (text,blocks)=extent(sections).ok_or("E_LIMIT: exact authored document extent")?;
        let parent=super::interaction_admission_extent(s)?.saturating_mul(8);let needed_memory=parent.saturating_add(text.saturating_mul(512).max(blocks.saturating_mul(16_384)));
        let needed_work=text.div_ceil(8).saturating_add(blocks.saturating_mul(4)).saturating_add(128);
        if memory<needed_memory||work<needed_work{s.blocker=json!({"kind":if memory<needed_memory{"memory"}else{"renewable-work-grant"},"minimumMemoryBytes":needed_memory,"minimumWork":needed_work,"actualNativeSourceAnswerRetained":true});return Ok(());}
        let mut blocker=Value::Null;
        if let Some((publication,used))=derive(s,grant,work,c,&mut blocker){
            if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source publication".into());}
            s.answers["nativePublication"]=publication;s.answers["nativePublicationWork"]["state"]=json!("editable-native-document");
            experience(s,"native-semantic-publication-layout",used,None,Value::Null);s.blocker=Value::Null;return Ok(());
        }
        if blocker["minimumMemoryBytes"].as_u64().is_some_and(|n|n>memory)||blocker["requestedWorkspaceWork"].as_u64().is_some_and(|n|n>work)||blocker["requestedPrimitiveWork"].as_u64().is_some_and(|n|n>grant["primitiveWork"].as_u64().unwrap_or(1_000_000)){s.blocker=blocker;return Ok(());}
        s.answers["nativePublicationWork"]["state"]=json!("unresolved");
        s.answers["nativePublicationAvailability"]=json!({"actualDocumentSourceCreated":false,"actualOriginalNativeSectionsRetained":true,"actualOriginalPublicationBlocker":blocker,"externalEffectsAuthorized":false});s.phase="done".into();s.blocker=Value::Null;return Ok(());
    }
    if state=="editable-native-document"{
        let (blocks,expected)=editable_source(s)?;let (_,_,xml_extent)=super::super::integration_report::block_extent(&blocks);
        let required_work=xml_extent.saturating_mul(20).saturating_add(1024);
        let required_memory=super::interaction_admission_extent(s)?.saturating_mul(8).saturating_add(xml_extent.saturating_mul(12));
        if work<required_work||memory<required_memory{s.blocker=json!({"kind":if memory<required_memory{"memory"}else{"renewable-work-grant"},"minimumMemoryBytes":required_memory,"minimumWork":required_work,"actualNativeLayoutSourceRetained":true});return Ok(());}
        match editable_docx(s,blocks,expected,grant,c){
            Ok((artifact,used))=>{s.answers["nativePublication"]["actualEditableDocumentArtifacts"]=json!([artifact]);s.answers["nativePublicationWork"]["state"]=json!("native-artifact-source-prepared");s.answers["nativePublicationAvailability"]=Value::Null;experience(s,"native-editable-document-encoding",used,Some(true),Value::Null);}
            Err(error)if error.starts_with("E_CANCELLED")=>return Err(error),
            Err(error)=>{s.answers["nativePublicationWork"]["state"]=json!("partial-native-artifact-source");s.answers["nativePublicationAvailability"]=json!({"actualDocumentSourceCreated":true,"actualEditableDocumentEncoded":false,"actualEditableDocumentBlocker":error,"externalEffectsAuthorized":false});}
        }
        s.phase="done".into();s.blocker=Value::Null;super::visual_artifact_dialogue::observe(s);return Ok(());
    }
    Err("E_STATE: unknown common native publication phase".into())
}
