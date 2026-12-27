//! Turn an actual native, source-grounded narrative into a coordinated editable
//! publication without fabricating a source document or changing the answer.
use super::*;
use std::collections::BTreeSet;
fn legacy_explicit_request(text:&str)->bool{
 let words=text.to_lowercase().split(|c:char|!c.is_alphabetic()).filter(|v|!v.is_empty()).map(str::to_owned).collect::<Vec<_>>();
 let creation=words.iter().take(6).any(|w|matches!(w.as_str(),"write"|"compose"|"draft"|"create"|"make"|"prepare"|"produce"|"develop"|"design"|"generate"|"outline"));
 let document=words.iter().any(|w|matches!(w.as_str(),"document"|"publication"|"presentation"|"deck"|"slides"|"handbook"|"booklet"|"report"|"guide"|"manual"|"essay"|"proposal"));
 creation&&document&&!words.windows(2).any(|v|matches!(v,[a,b]if matches!(a.as_str(),"no"|"without"|"avoid"|"not")&&matches!(b.as_str(),"document"|"publication"|"file"|"slides"|"report")))
}
fn qualified_request(s:&Interaction,grant:&Value,budget:&mut u64,c:&AtomicBool)->bool{
 let contract=&s.objective_analysis["sourceObligationContract"];
 if contract["schema"]!="asterion.control.original-objective-obligation-graph/1"||contract["originalObjective"]!=s.text||contract["originalSha256"]!=asterion_store::persistence::hash(s.text.as_bytes()){return legacy_explicit_request(&s.text);}
 let token_work=contract["sourceTokens"].as_array().map_or(0,Vec::len)as u64;if token_work>*budget{return false;}*budget-=token_work;let requested=control_language_structure::discourse::requested_content_clauses(contract);
 if requested.is_empty(){return false;}
 let allowed=requested.iter().filter(|r|r["negativeDirectiveSignal"]!=true).filter_map(|r|r["clauseId"].as_u64()).collect::<BTreeSet<_>>();
 let creates=["write","compose","draft","create","make","prepare","produce","develop","design","generate","outline"];
 let documents=["document","publication","presentation","deck","slides","handbook","booklet","report","guide","manual","essay","proposal"];
 let words=|v:&str|v.to_lowercase().split(|c:char|!c.is_alphabetic()).filter(|w|!w.is_empty()).map(str::to_owned).collect::<Vec<_>>();
 let direct=|r:&Value|r["role"].as_str().is_some_and(|v|matches!(v,"obj"|"iobj"|"object"|"nsubj:pass"));
 for row in &requested{if row["negativeDirectiveSignal"]==true{continue;}if words(row["originalPredicate"].as_str().unwrap_or("")).iter().any(|v|creates.contains(&v.as_str()))&&row["originalArgumentRoles"].as_array().into_iter().flatten().filter(|r|direct(r)).any(|r|words(r["originalText"].as_str().unwrap_or("")).iter().any(|v|documents.contains(&v.as_str()))){return true;}}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4;let language=s.language.split(['-','_']).next().unwrap_or("en");
 let model=if language=="en"{control_language_structure::embedded::model(memory).ok()}else{control_language_structure::multilingual_pack::get(language,memory).ok().flatten().map(|p|&p.model)};
 let Some(model)=model.filter(|v|contract["sourceStructureRevision"]==v.revision)else{return false;};
 let ontology=json!([{"operationId":"compose-publication","anchorConcepts":creates.iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"v","sourceRole":"predicate"})).chain(documents.iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"n","sourceRole":"argument"}))).collect::<Vec<_>>()}]);
 let work=(contract["sourceTokens"].as_array().map_or(0,Vec::len)as u64).saturating_mul(16).saturating_add((creates.len()+documents.len())as u64*16);
 if work>*budget/4{return false;}
 let Ok(reading)=control_language_structure::operation_grounding::acquire(model,&s.text,contract,&ontology,None,work,memory,c)else{return false;};let Some(used)=reading["actualWorkThisGrant"].as_u64().filter(|v|*v<=work)else{return false;};*budget=budget.saturating_sub(used);
 for row in reading["actualNativeOperationReadings"].as_array().into_iter().flatten(){if row["actualOriginalNegativeDirective"]==true||row["originalClauseId"].as_u64().is_none_or(|id|!allowed.contains(&id)){continue;}for op in row["candidateOperations"].as_array().into_iter().flatten(){if op["operationId"]!="compose-publication"{continue;}let mut predicate=false;let mut target=false;for w in op["originalAcquiredRoleWitnesses"].as_array().into_iter().flatten(){if w["actualOriginalRoleAttachment"]=="competing-original-structural-role-head"||!(w["exactSourceConceptLabel"]==true||w["uniqueOriginalSourceSense"]==true){continue;}let role=w["actualSourceRole"].as_str().unwrap_or("");predicate|=role=="predicate";target|=matches!(role,"obj"|"iobj"|"object"|"nsubj:pass");}if predicate&&target{return true;}}}
 false
}
fn trace(root:&Value,p:&str)->Option<Value>{Some(json!({"pointer":p,"originalValue":root.pointer(p)?}))}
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
fn derive(s:&Interaction,grant:&Value,budget:u64,c:&AtomicBool)->Option<(Value,u64)>{
 if s.phase!="done"||s.answers["nativePublication"].is_object()||s.answers["candidate"]["actualDocumentSourceCreated"]==true||budget==0{return None;}
 if s.answers["status"]!="source-grounded-long-form-synthesis"||s.answers["actualEvidenceClosureVerified"]!=true||s.answers["allHypothesesMarkedConditional"]!=true{return None;}
 let sections=s.answers["sections"].as_array().filter(|v|!v.is_empty())?;
 let held=super::super::engineering::resident_bytes(&encode(s).ok()?).ok()?.saturating_mul(2);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20).checked_sub(held)?;
 let copy_capacity=(memory/512).min(budget.saturating_mul(8));let block_capacity=(memory/16_384).min(budget);
 let mut roots=BTreeSet::<String>::new();roots.insert(s.source.clone());let mut trace_rows=Vec::<Value>::new();let mut blocks=Vec::<Value>::new();let mut copy=String::new();
 let original=json!({"answers":s.answers,"meaning":s.meaning,"plan":s.plan,"capabilityPlans":s.capability_plans});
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
 let visual=&s.answers["visualAugmentation"];let visual_valid=visual["actualAnswerTraceIndependentlyRechecked"]==true&&visual["sourceRoot"]==s.source&&visual["sourceWorldTruthInferred"]==false&&visual["sourceTrace"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|v|v["pointer"].as_str().and_then(|p|original.pointer(p)).is_some_and(|a|*a==v["originalValue"])));
 let representation=if visual_valid{json!({"representation":visual["selectedRepresentation"],"sourceTrace":visual["sourceTrace"],"actualSourceTraceVerified":true,"sourceWorldTruthInferred":false})}else{Value::Null};
 let argument_visual=argument_visual_program(&s.answers,memory/4,&mut source_work,c);
 let original_answer_digest=crate::voice::scorer::sha256(serde_json::to_string(&original).ok()?.as_bytes());let lineage=json!({"schema":"asterion.control.semantic-publication-lineage/1","sourceRoot":s.source,"sourceRoots":roots,"originalObjective":s.text,"originalObjectiveSha256":crate::voice::scorer::sha256(s.text.as_bytes()),"originalAnswerSha256":original_answer_digest,"reportDigest":s.answers["reportDigest"],"sourceCopy":copy,"sourceTrace":trace_rows,"copyBlocks":blocks,"coordinatedVisualSemantics":representation,"coordinatedArgumentVisualProgram":argument_visual,"actualSourceTraceVerified":true,"allNativeSectionsPreserved":true,"actualEvidenceClosureVerified":true,"worldTruthEstablished":false,"originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
 let title=s.text.chars().take(150).collect::<String>();let mut child=grant.clone();child["memoryBytes"]=json!(memory);child["work"]=json!(source_work);let request=json!({"objective":s.text,"originalRequest":s.text,"sourceRoot":s.source,"source":{"kind":"editorial-publication","title":title,"prose":copy},"grant":child});
 let features=["warm palette","cool palette","dark background","light background","compact design","spacious design","serif typography","sans-serif typography","angular forms","smooth forms","restrained forms","expressive forms"].iter().map(|v|v.to_string()).collect::<Vec<_>>();let mut author=super::dialogue::author_visual_nominal_orders(s,&features);author["actualSourceAppearanceBasis"]=super::semantic_scene_creation::appearance_basis(s);author["visualMechanismCompetence"]=super::visual_render_review::competence_hint(s,&copy,&s.text);let candidate=super::super::engineering::visual_document::compose_semantic_publication(&request,c,&lineage,&author).ok()?;let work=candidate["workspaceWorkCharged"].as_u64()?;
 if work>source_work||candidate["actualDocumentSourceCreated"]!=true||candidate["sourceRoot"]!=s.source||candidate["actualVisualRenderedInThisRequest"]!=false||candidate["externalEffectsAuthorized"]!=false{return None;}
 Some((json!({"schema":"asterion.control.native-conversation-publication/1","sourceRoot":s.source,"originalObjectiveSha256":lineage["originalObjectiveSha256"],"sourceTrace":trace_rows,"reportDigest":s.answers["reportDigest"],"sourceCopy":copy,"copyBlocks":blocks,"coordinatedVisualSemantics":representation,"coordinatedArgumentVisualProgram":argument_visual,"candidate":candidate,"sourceAnswerPreserved":true,"actualSourceTraceVerified":true,"allNativeSectionsPreserved":true,"originalObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}),work.saturating_add(budget.saturating_sub(source_work))))
}
pub(super) fn observe(s:&mut Interaction,grant:&Value,budget:u64,c:&AtomicBool){
 if s.phase!="done"||s.answers["nativePublication"].is_object(){return;}let mut available=budget;let qualified=qualified_request(s,grant,&mut available,c);let scope_work=budget.saturating_sub(available);if scope_work>0{experience(s,"visual.native-publication-request-scope",scope_work,None,Value::Null);}if !qualified{return;}
 if let Some((v,work))=derive(s,grant,available,c){
  if c.load(Ordering::Acquire)||super::super::engineering::resident_bytes(&v).map_or(true,|n|n>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8){return;}
  s.answers["nativePublication"]=v;s.answers["nativePublicationAvailability"]=Value::Null;experience(s,"visual.native-semantic-publication",work,Some(true),Value::Null);
 }else if s.answers["status"]=="source-grounded-long-form-synthesis"&&s.answers["actualEvidenceClosureVerified"]==true{
  s.answers["nativePublicationAvailability"]=json!({"state":"source-qualified-publication-not-produced-in-current-grant","actualOriginalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalReportDigest":s.answers["reportDigest"],"actualOriginalSectionsRetained":s.answers["sections"].as_array().map_or(0,Vec::len),"actualCurrentPublicationWorkBudget":budget,"nativeSourceAnswerPreserved":true,"actualDocumentSourceCreated":false,"externalEffectsAuthorized":false});
 }
}
