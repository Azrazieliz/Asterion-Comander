//! Complete source-conditioned multi-obligation visual explanation. This
//! joins the ordinary request's independently expressed intent clauses to
//! actual canonical source observations rather than choosing a single path
//! on the highest lexical match. Counts are of explicit source objects or
//! labels; directions and topology are represented, not operational facts.
use super::*;
#[path="source_visual_scene_discourse.rs"]
mod source_visual_scene_discourse;
#[path="source_visual_episode_discourse.rs"]
mod source_visual_episode_discourse;
#[path="source_acoustic_episode_discourse.rs"]
mod source_acoustic_episode_discourse;
#[path="source_visual_measurement.rs"]
mod source_visual_measurement;
#[path="source_visual_semantic_continuity.rs"] mod source_visual_semantic_continuity;
#[path="source_visual_relational_comparison.rs"] mod source_visual_relational_comparison;
#[path="source_live_interface_reasoning.rs"] mod source_live_interface_reasoning;
#[path="source_multilingual_visual_references.rs"] mod source_multilingual_visual_references;
#[path="source_interaction_evidence_plan.rs"] mod source_interaction_evidence_plan;
#[path="source_visual_cross_source_explanation.rs"]
mod source_visual_cross_source_explanation;
#[path="source_visual_reference_continuation.rs"]
mod source_visual_reference_continuation;
#[path="source_visual_discourse_program.rs"]
mod source_visual_discourse_program;
#[path="source_visual_obligation_outcomes.rs"]
mod source_visual_obligation_outcomes;
#[path="source_visual_counterfactual.rs"]
mod source_visual_counterfactual;
use control_perception_core::source_quantity_constraint_graph;
#[path="source_quantity_network_context.rs"]mod source_quantity_network_context;
#[path="source_visual_explanatory_context.rs"]
mod source_visual_explanatory_context;
#[path="source_visual_query_binding.rs"]
mod source_visual_query_binding;
#[path="source_native_event_route_receipt.rs"]
mod source_native_event_route_receipt;
#[derive(Clone,Copy,Debug,Eq,PartialEq,Ord,PartialOrd)]enum Need{Hierarchy,Outside,Compare,Count,Direction,Consequence,Semantics,Overview,Measure}
fn words(s:&str)->Vec<String>{s.to_lowercase().split(|c:char|!c.is_alphanumeric()).filter(|x|!x.is_empty()).map(str::to_owned).collect()}
fn stem(s:&str)->String{if s.len()>4&&s.ends_with("ies"){format!("{}y",&s[..s.len()-3])}else if s.len()>3&&s.ends_with('s')&&!s.ends_with("ss"){s[..s.len()-1].into()}else{s.into()}}
fn terms(s:&str)->BTreeSet<String>{words(s).into_iter().map(|s|stem(&s)).filter(|x|x.len()>1&&!matches!(x.as_str(),"the"|"and"|"for"|"with"|"from"|"what"|"which"|"how"|"why"|"source"|"original"|"this"|"shown"|"drawn"|"each"|"their"|"among"|"between"|"actual"|"visible"|"component"|"object"|"system"|"image"|"diagram"|"meaning"|"role"|"central"|"number"|"shared"|"compare"|"identify"|"trace"|"explain"|"interpret"|"deciding"|"becomes"|"unavailable")).collect()}
fn kind(n:Need)->&'static str{match n{Need::Hierarchy=>"nested-source-organization",Need::Outside=>"outside-source-boundary",Need::Compare=>"source-group-comparison",Need::Count=>"source-occurrence-count",Need::Direction=>"directed-source-connection",Need::Consequence=>"source-topological-consequence",Need::Semantics=>"source-meaning-and-uncertainty",Need::Overview=>"source-overview",Need::Measure=>"source-dimensional-measurement"}}
#[derive(Clone)]struct Clause{start:usize,end:usize,text:String,needs:BTreeSet<Need>,native:Value,qualified:BTreeMap<Need,Vec<Value>>,structure:Value,negative:bool,modifiers:Vec<Value>}
// Preserve broad original sentence scopes until actual native role acquisition
// supplies finer coordinated/subordinate scopes; a vocabulary list cannot
// decide what the source asks or where an independent obligation begins.
fn clauses(s:&str)->Vec<Clause>{let mut cuts=vec![0];for(i,c)in s.char_indices(){if matches!(c,'.'|'?'|'!'|';'|'\n'|'。'|'？'|'！'){cuts.push(i+c.len_utf8());}}cuts.push(s.len());cuts.sort();cuts.dedup();let mut out=Vec::new();for pair in cuts.windows(2){let part=&s[pair[0]..pair[1]];let left=part.len()-part.trim_start().len();let right=part.trim_end().len();if left>=right{continue;}let a=pair[0]+left;let b=pair[0]+right;out.push(Clause{start:a,end:b,text:s[a..b].to_owned(),needs:BTreeSet::new(),native:Value::Null,qualified:BTreeMap::new(),structure:Value::Null,negative:false,modifiers:vec![]});}out}
fn span(v:&Value)->Option<(usize,usize)>{let a=usize::try_from(v[0].as_u64()?).ok()?;let b=usize::try_from(v[1].as_u64()?).ok()?;(a<b).then_some((a,b))}
fn overlaps(a:(usize,usize),b:(usize,usize))->bool{a.0<b.1&&b.0<a.1}
fn operation_concepts()->[(Need,&'static[&'static str]);10]{[(Need::Hierarchy,&["hierarchy","containment","enclosure","contain","nest"]),(Need::Outside,&["exterior","outside","external","exclusion"]),(Need::Compare,&["comparison","compare","contrast","similarity"]),(Need::Count,&["enumeration","count","quantity","numeration"]),(Need::Direction,&["direction","connection","connect","route","trajectory","trace"]),(Need::Consequence,&["consequence","dependency","depend","failure","impact"]),(Need::Semantics,&["semantics","interpretation","uncertainty","denote","meaning","evidence","infer","conclude","establish","prove","support","indicate","importance"]),(Need::Overview,&["description","describe","explain","overview"]),(Need::Semantics,&["qualification","limitation","distinguish"]),(Need::Measure,&["width","height","length","area","distance","duration","time interval","magnitude","measurement","measure","size","extent"])]}
const OPERATION_CURSOR:&str="nativeVisualOriginalOperationGrounding";
const OPERATION_SCHEMA:&str="asterion.control.original-source-operation-grounding/3";
/// Native relation forms are shared with the common semantic graph. Only
/// measured/derived source-coordinate relations independent of a competing
/// whole-scene interpretation can enter that graph as direct projections.
pub(super) fn canonical_native_relation_atoms(r:&Value)->Vec<(&'static str,bool)>{
 if !matches!(r["status"].as_str(),Some("measured"|"derived")){return vec![];}
 source_visual_query_binding::predicate_relation(r)
}
pub(super) fn source_operation_ontology()->Value{json!(operation_concepts().into_iter().map(|(n,anchors)|json!({"operationId":kind(n),"anchorConcepts":anchors.iter().flat_map(|lemma|["v","n","a","r"].into_iter().map(move|part|json!({"lemma":lemma,"partOfSpeech":part,"sourceRole":if part=="v"{"predicate"}else{"any"}}))).collect::<Vec<_>>()})).collect::<Vec<_>>())}
fn need_for(id:&str)->Option<Need>{[Need::Hierarchy,Need::Outside,Need::Compare,Need::Count,Need::Direction,Need::Consequence,Need::Semantics,Need::Overview,Need::Measure].into_iter().find(|n|kind(*n)==id)}
/// A quantity mentioned inside an epistemic proposition is not a request
/// to measure it. An explicit measurement/count predicate, or an actual
/// interrogative/requested dimension argument, licenses the operation.
/// Keep other scope candidates as unresolved meaning, not fabricated
/// standalone requested tasks. This uses original role proof, not domain
/// nouns or the answer to select an interpretation.
fn requested_operation_role(n:Need,scope:&Value,option:&Value,contract:&Value,role_qualified:bool)->bool{
 if !role_qualified{return false;}
 if !matches!(n,Need::Count|Need::Measure){return true;}
 let id=kind(n);let witnesses=option["originalAcquiredRoleWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let exact=|w:&Value|w["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|v|!v.is_empty())&&w["actualOriginalRoleAttachment"]!="competing-original-structural-role-head";
 if [scope["uniquePredicateOperationReading"].as_str(),scope["actualUniqueJointSourceScopeCandidate"].as_str()].contains(&Some(id))&&witnesses.iter().any(|w|w["actualSourceRole"]=="predicate"&&exact(w)){return true;}
 let direct=witnesses.iter().any(|w|exact(w)&&w["uniqueOriginalSourceSense"]==true&&w["actualSourceRole"].as_str().is_some_and(|v|v.starts_with("nsubj")||matches!(v,"subject"|"obj"|"object"|"iobj"|"obl:arg")));
 if !direct{return false;}
 let spans=scope["actualOriginalScope"]["sourceSpans"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 let wh=contract["sourceTokens"].as_array().into_iter().flatten().any(|t|spans.contains(&t["originalSpan"])&&t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("PronType=Int")||v.contains("Mood=Int")));
 let focus=&scope["actualOriginalScope"]["actualOriginalCoordinatedReadOnlyFocusContext"];let marker=&focus["actualOriginalInterrogativeToken"];
 let coordinated=focus["externalEffectsAuthorized"]==false&&marker.is_object()&&spans.contains(&marker["originalSpan"])&&contract["sourceTokens"].as_array().into_iter().flatten().any(|t|t==marker)&&contract["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten().any(|r|r["questionPunctuation"]==true&&r["byteSpan"]==focus["actualOriginalScopeSpan"]);
 wh||coordinated||scope["actualOriginalDirectiveMorphology"]==true
}
/// Shared native original-source operation grounding is the only lexical
/// operation acquisition. Exact source clause scopes and independently
/// acquired semantic predicate/argument roles survive the result. A lexical
/// ontology candidate is not an independently established complete intent.
fn acquire_structure(s:&mut Interaction,clauses:&mut Vec<Clause>,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mem=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let actual_language=crate::cognition::workspace::source_requested_operation::language_for_structure(s,grant)?;let language=actual_language.as_str();let english=language=="en";
 let model=if english{match control_language_structure::embedded::model(mem/2){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(json!({"state":"resource-deferred","sourceIntentUnresolved":true})),Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(language,mem/2){Ok(Some(v))=>&v.model,Ok(None)=>return Ok(json!({"state":"original-multilingual-structure-not-admitted","sourceIntentUnresolved":true})),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(json!({"state":"resource-deferred","sourceIntentUnresolved":true})),Err(e)=>return Err(e)}};
 let contract=crate::cognition::workspace::source_requested_operation::request_contract(s,model,mem,c)?;
 if contract.is_null(){return Ok(json!({"state":"native-structure-unresolved","sourceIntentUnresolved":true}));}
 let quantity=&contract["actualOriginalScopedQuantityCandidates"];
 let retained_quantity_scope=source_quantity_network_context::available(s)&&(quantity["actualOriginalQuantityRoleCandidates"].as_array().is_some_and(|v|!v.is_empty())||quantity["actualUnresolvedOriginalQuantityScopes"].as_array().is_some_and(|v|!v.is_empty()))&&contract["actualOriginalRequestSentenceSegments"].as_array().is_some_and(|v|v.iter().any(|r|r["questionPunctuation"]==true));
 let focus_alternatives=control_language_structure::discourse::read_only_requested_focus_scopes(&contract);
 // A current source correction has a previously qualified complete
 // quantity/conditional proof carrier. A newly split read scope must
 // not erase the source context on which that correction depends.
 let mut requested=contract.clone();let mut scopes=if retained_quantity_scope{control_language_structure::discourse::read_only_requested_content_hypotheses(&contract)}else{focus_alternatives.clone()};scopes.extend(contract["candidateObligations"].as_array().into_iter().flatten().filter(|v|v["negativeDirectiveSignal"]==true).cloned());requested["candidateObligations"]=json!(scopes);let original_sha=asterion_store::persistence::hash(s.text.as_bytes());let ontology=source_operation_ontology();let source_contract_digest=asterion_store::persistence::hash(json!([requested,ontology]).to_string().as_bytes());let old=&s.discourse[OPERATION_CURSOR];let exact=old["actualOperationGroundingSchema"]==OPERATION_SCHEMA&&old["actualOriginalSource"]==s.source&&old["actualOriginalObjectiveSha256"]==original_sha&&old["actualNativeStructureRevision"]==model.revision&&old["actualOriginalContractAndOntologySha256"]==source_contract_digest;let checkpoint=if exact{old.get("checkpoint").filter(|p|p.is_object()&&p["state"]["schema"]==OPERATION_SCHEMA)}else{None};let completed=old.get("completedGrounding").filter(|v|exact&&v["complete"]==true&&v["schema"]==OPERATION_SCHEMA&&old["actualCompletedGroundingDigest"]==asterion_store::persistence::hash(v.to_string().as_bytes()));
 let native=if let Some(v)=completed{v.clone()}else{match control_language_structure::operation_grounding::acquire(model,&s.text,&requested,&ontology,checkpoint,grant["work"].as_u64().unwrap_or(10000)/6,mem/2,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>json!({"state":"resource-deferred","blocker":e,"actualNativeOperationReadings":[],"complete":false}),Err(e)=>return Err(e)}};if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source visual obligations".into());}
 if s.discourse.is_null(){s.discourse=json!({});}s.discourse[OPERATION_CURSOR]=json!({"actualOperationGroundingSchema":OPERATION_SCHEMA,"actualOriginalSource":s.source,"actualOriginalObjectiveSha256":original_sha,"actualNativeStructureRevision":model.revision,"actualOriginalContractAndOntologySha256":source_contract_digest,"checkpoint":native["checkpoint"],"completedGrounding":if native["complete"]==true{native.clone()}else{Value::Null},"actualCompletedGroundingDigest":if native["complete"]==true{json!(asterion_store::persistence::hash(native.to_string().as_bytes()))}else{Value::Null}});
 for scope in native["actualNativeOperationReadings"].as_array().into_iter().flatten(){let Some(ps)=span(&scope["originalPredicateSpan"])else{continue;};let mut exact_scope=ps;for p in scope["actualOriginalScope"]["sourceSpans"].as_array().into_iter().flatten().filter_map(span){exact_scope.0=exact_scope.0.min(p.0);exact_scope.1=exact_scope.1.max(p.1);}let Some(raw)=s.text.get(exact_scope.0..exact_scope.1)else{continue;};if !clauses.iter().any(|cl|(cl.start,cl.end)==exact_scope){clauses.push(Clause{start:exact_scope.0,end:exact_scope.1,text:raw.into(),needs:BTreeSet::new(),native:Value::Null,qualified:BTreeMap::new(),structure:json!([scope]),negative:scope["actualOriginalNegativeDirective"]==true,modifiers:scope["actualOriginalModifierObligations"].as_array().cloned().unwrap_or_default()});}let qualified_pred=scope["uniquePredicateOperationReading"].as_str().or_else(||scope["actualUniqueJointSourceScopeCandidate"].as_str());let options=scope["candidateOperations"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  for option in options{let Some(id)=option["operationId"].as_str()else{continue;};let Some(n)=need_for(id)else{continue;};let witnesses=option["originalAcquiredRoleWitnesses"].as_array().map(Vec::as_slice).unwrap_or(&[]);let role_qualified=|r:&Value|{if r["actualOriginalRoleAttachment"]=="competing-original-structural-role-head"{return false;}let shared=r["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|s|!s.is_empty());if !shared{return false;}if r["actualSourceRole"]=="predicate"{return qualified_pred==Some(id);}if r["uniqueOriginalSourceSense"]!=true&&!(scope["actualQualifiedReadOnlyArgumentOperationCandidate"]==id&&r["exactSourceConceptLabel"]==true&&r["actualSourceRole"].as_str().is_some_and(|role|matches!(role,"obj"|"object"|"iobj"|"obl:arg"))){return false;}!options.iter().filter(|x|x["operationId"]!=id).any(|x|x["originalAcquiredRoleWitnesses"].as_array().into_iter().flatten().any(|other|other["actualOriginalRoleSpan"]==r["actualOriginalRoleSpan"]&&other["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|s|!s.is_empty())))};
   let role_proof=witnesses.iter().any(role_qualified);let qualified=requested_operation_role(n,scope,option,&contract,role_proof);let spans=witnesses.iter().filter_map(|r|span(&r["actualOriginalRoleScopeSpan"]).or_else(||span(&r["actualOriginalRoleSpan"]))).collect::<Vec<_>>();let in_clause=|cl:&Clause|overlaps((cl.start,cl.end),ps)||spans.iter().any(|p|overlaps((cl.start,cl.end),*p));
   for cl in clauses.iter_mut().filter(|cl|in_clause(cl)){if qualified&&(cl.start,cl.end)==exact_scope{cl.needs.insert(n);}let evidence=json!({"actualNativeOriginalOperationScope":scope,"actualNativeOperationReading":option,"actualAcquiredOriginalLexicalRoleProof":role_proof,"actualQualifiedNativeSourceOperationRole":qualified,"actualSourceStructureRevision":model.revision,"completeNativeIntentNotEstablished":true});if (cl.start,cl.end)==exact_scope{cl.negative|=scope["actualOriginalNegativeDirective"]==true;for m in scope["actualOriginalModifierObligations"].as_array().into_iter().flatten(){if !cl.modifiers.contains(m){cl.modifiers.push(m.clone());}}if qualified{cl.qualified.entry(n).or_default().push(evidence.clone());}}if cl.structure.is_null(){cl.structure=json!([]);}if let Some(a)=cl.structure.as_array_mut(){a.push(evidence);}}
  }
 }
 Ok(json!({"actualOriginalStructuralObligationContract":contract,"actualSharedOriginalOperationGrounding":native,"actualOriginalRetainedQuantityScopeCarrier":retained_quantity_scope,"actualOriginalAlternativeReadOnlyFocusScopes":focus_alternatives,"originalSourceIntentCandidatesNotEstablishedTruth":true}))
}
fn semantic_predicate_operations(v:&Value,out:&mut BTreeSet<Need>){if let Some(p)=v["predicate"].as_str(){match p{"contains"|"inside"|"part_of"|"member_of"=>{out.insert(Need::Hierarchy);},"outside"|"external_to"=>{out.insert(Need::Outside);},"same_as"|"different_from"|"compare"|"similar_to"=>{out.insert(Need::Compare);},"count"|"count_of"|"cardinality"=>{out.insert(Need::Count);},"width"|"height"|"area"|"length"|"distance"|"duration"|"magnitude"|"measure"|"measurement"=>{out.insert(Need::Measure);},"connected_to"|"connects_to"|"directed_connection"|"reachable"|"before"|"after"=>{out.insert(Need::Direction);},"depends_on"|"causes"|"leads_to"|"prevents"=>{out.insert(Need::Consequence);},_=>{}}}match v{Value::Array(a)=>for x in a{semantic_predicate_operations(x,out)},Value::Object(o)=>for x in o.values(){semantic_predicate_operations(x,out)},_=>{}}}
fn admit_compositional_source_meaning(s:&Interaction,cl:&mut Clause,contract:&Value){if !cl.native.is_null()||cl.negative||cl.qualified.len()!=1{return;}let mut readings=vec![];for rows in cl.qualified.values(){for r in rows{if r["actualQualifiedNativeSourceOperationRole"]!=true{continue;}if let Some(value)=control_language_structure::operation_grounding::compositional_read_only_operation_meaning(&s.text,[cl.start,cl.end],&r["actualNativeOriginalOperationScope"],&r["actualNativeOperationReading"],&contract["actualOriginalStructuralObligationContract"]){if !readings.contains(&value){readings.push(value);}}}}if readings.len()==1{cl.native=readings.pop().unwrap();}}
fn admit_native_clause(cl:&mut Clause){if !matches!(cl.native["act"].as_str(),Some("query"|"count-query"|"alternative-query"|"compare-query"|"comparison-query")){return;}let mut acquired=BTreeSet::new();match cl.native["act"].as_str(){Some("count-query")=>{acquired.insert(Need::Count);},Some("compare-query"|"comparison-query")=>{acquired.insert(Need::Compare);},_=>{}}semantic_predicate_operations(&cl.native,&mut acquired);for n in acquired{cl.needs.insert(n);cl.qualified.entry(n).or_default().push(json!({"actualNativeClauseSemanticMeaning":cl.native,"actualOriginalClauseByteSpan":[cl.start,cl.end],"actualNativeTypedOperation":kind(n),"nativeSemanticReadingNotIndependentSourceTruth":true}));}}
fn valid(o:&Value)->bool{o["scope"].is_object()&&o["sourceFacts"].as_array().is_some_and(|x|!x.is_empty())}
fn scope(o:&Value)->String{asterion_store::persistence::hash(o["scope"].to_string().as_bytes())}
fn coord(o:&Value)->Option<[f64;4]>{let b=serde_json::from_value::<[f64;4]>(o["normalizedBounds"].clone()).ok()?;(b.iter().all(|x|x.is_finite()&&*x>=0.&&*x<=1.)&&b[0]<b[2]&&b[1]<b[3]).then_some(b)}
fn point(o:&Value)->Option<[f64;2]>{if let Some(b)=coord(o){return Some([(b[0]+b[2])/2.,(b[1]+b[3])/2.]);}for a in o["sourceAttributes"].as_array().into_iter().flatten(){if let Ok(p)=serde_json::from_value::<[f64;2]>(a["actualNormalizedTextAnchor"].clone()){if p.iter().all(|v|v.is_finite()&&*v>=0.&&*v<=1.){return Some(p);}}}None}
fn area(b:[f64;4])->f64{(b[2]-b[0])*(b[3]-b[1])}
fn contains(b:[f64;4],p:[f64;2])->bool{p[0]>=b[0]&&p[0]<=b[2]&&p[1]>=b[1]&&p[1]<=b[3]}
fn enclosed(a:[f64;4],b:[f64;4])->bool{a[0]<=b[0]&&a[1]<=b[1]&&a[2]>=b[2]&&a[3]>=b[3]&&area(a)>area(b)*1.03}
fn norm(s:&str)->String{words(s).join(" ")}
#[derive(Clone)]struct Label{id:String,text:String,point:[f64;2],scope:String,source:Value}
#[derive(Clone)]struct Region{id:String,b:[f64;4],scope:String,source:Value}
#[derive(Clone)]struct Group{r:Region,title:Option<Label>,labels:Vec<Label>,parent:Option<String>}
fn source_labels(scene:&Value)->Vec<Label>{let mut labels=Vec::new();for (id,o)in scene["occurrences"].as_object().into_iter().flatten(){if !valid(o){continue;}let Some(p)=point(o)else{continue;};for c in o["sourceCues"].as_array().into_iter().flatten(){let authority=c["authority"].as_str().unwrap_or("");let authority=authority.strip_prefix("candidate-source-projection:").unwrap_or(authority);if !matches!(authority,"exact-selected-serialized-source-text"|"attributed-original-document-text"|"original-document-text-geometry")&&!authority.contains("ocr-hypothesis")&&authority!="native-source-recording-visual-text-recognition-hypothesis"{continue;}let Some(text)=c["text"].as_str().filter(|x|!x.trim().is_empty())else{continue;};if c["sourceFacts"].as_array().is_none_or(|x|x.is_empty()){continue;}labels.push(Label{id:id.clone(),text:text.into(),point:p,scope:scope(o),source:json!({"actualOriginalSourceOccurrenceId":id,"actualSourceCue":c,"actualSourceScope":o["scope"],"sourcePoint":p})});}}labels}
fn regions(scene:&Value)->Vec<Region>{scene["occurrences"].as_object().into_iter().flatten().filter_map(|(id,o)|{if !valid(o)||o["observationKind"].as_str().is_some_and(|s|s.contains("text-anchor")||s.contains("text-block")){return None;}Some(Region{id:id.clone(),b:coord(o)?,scope:scope(o),source:json!({"actualOriginalSourceOccurrenceId":id,"actualSourceScope":o["scope"],"actualSourceBounds":o["normalizedBounds"],"actualSourceFactReferences":o["sourceFacts"]})})}).collect()}
fn group_name(g:&Group)->String{g.title.as_ref().map(|x|x.text.clone()).unwrap_or_else(||"unlabelled projected boundary".into())}
fn make_groups(regions:&[Region],labels:&[Label],c:&AtomicBool)->Result<Vec<Group>,String>{let mut groups=Vec::new();for r in regions{if c.load(Ordering::Acquire){return Err("E_CANCELLED: visual source group interpretation".into());}let ls=labels.iter().filter(|l|l.scope==r.scope&&contains(r.b,l.point)).cloned().collect::<Vec<_>>();let members=regions.iter().filter(|x|x.scope==r.scope&&enclosed(r.b,x.b)).count();if ls.iter().map(|l|&l.id).collect::<BTreeSet<_>>().len()<2||members<2{continue;}groups.push(Group{r:r.clone(),title:None,labels:ls,parent:None});}
 let copy=groups.clone();for g in &mut groups{let r=g.r.b;g.parent=copy.iter().filter(|p|p.r.scope==g.r.scope&&enclosed(p.r.b,r)).min_by(|a,b|area(a.r.b).total_cmp(&area(b.r.b))).map(|x|x.r.id.clone());let mut candidate=g.labels.iter().filter(|l|{let v=(l.point[1]-r[1])/(r[3]-r[1]);v<=0.27&&!copy.iter().any(|x|x.r.id!=g.r.id&&x.r.scope==g.r.scope&&enclosed(r,x.r.b)&&contains(x.r.b,l.point))}).collect::<Vec<_>>();candidate.sort_by(|a,b|{let score=|l:&Label|(l.point[1]-r[1])/(r[3]-r[1])+0.1*((l.point[0]-(r[0]+r[2])/2.)/(r[2]-r[0])).abs();score(a).total_cmp(&score(b))});if let Some(a)=candidate.first(){g.title=Some((*a).clone());}}
 Ok(groups)}
fn relevance(text:&str,objective:&str)->usize{let a=terms(text);let b=terms(objective);a.intersection(&b).count()}
fn group_candidates<'a>(groups:&'a[Group],objective:&str)->Vec<&'a Group>{let mut rows=groups.iter().filter(|g|g.title.as_ref().is_some_and(|t|relevance(&t.text,objective)>0)).collect::<Vec<_>>();rows.sort_by_key(|g|std::cmp::Reverse(g.title.as_ref().map_or(0,|t|relevance(&t.text,objective))));rows}
fn group_proof(scene:&Value,g:&Group)->Value{let relations=scene["relations"].as_object().into_iter().flatten().filter(|(_,r)|{let a=r["from"].as_str().unwrap_or("");let b=r["to"].as_str().unwrap_or("");(r["sourceRelation"].as_str().is_some_and(|x|x.contains("contain"))&&(a==g.r.id||b==g.r.id))||r["sourceRelation"]=="source-text-candidate-region-association"&&b==g.r.id&&g.labels.iter().any(|l|l.id==a)}).map(|(_,r)|r.clone()).collect::<Vec<_>>();json!({"actualProjectedBoundary":g.r.source,"actualConditionalHeading":g.title.as_ref().map(|l|&l.source),"actualOriginalContainedLabelWitnesses":g.labels.iter().map(|l|&l.source).collect::<Vec<_>>(),"actualNearestProjectedParentBoundary":g.parent,"actualOriginalCanonicalGroupingRelationWitnesses":relations,"projectedGroupingNotPhysicalContainment":true})}
fn heading_region<'a>(groups:&'a[Group],r:&str)->Option<&'a Group>{groups.iter().find(|x|x.r.id==r)}
fn label_for(id:&str,regions:&[Region],labels:&[Label],groups:&[Group])->(String,Vec<Value>){if let Some(g)=heading_region(groups,id){if let Some(t)=&g.title{return(t.text.clone(),vec![t.source.clone()]);}}let Some(r)=regions.iter().find(|r|r.id==id)else{return("unidentified source region".into(),vec![]);};let mut inside=labels.iter().filter(|l|l.scope==r.scope&&contains(r.b,l.point)).collect::<Vec<_>>();inside.sort_by(|a,b|{let dist=|l:&Label|(l.point[0]-(r.b[0]+r.b[2])/2.).hypot(l.point[1]-(r.b[1]+r.b[3])/2.);dist(a).total_cmp(&dist(b))});if inside.len()==1{return(inside[0].text.clone(),vec![inside[0].source.clone()]);}if !inside.is_empty(){return(format!("region with labels {}",inside.iter().map(|l|l.text.as_str()).collect::<Vec<_>>().join(" / ")),inside.iter().map(|l|l.source.clone()).collect());}("unlabelled source region".into(),vec![])}
fn distinct_labels(g:&Group,groups:&[Group])->BTreeMap<String,Vec<Label>>{let mut result=BTreeMap::<String,Vec<Label>>::new();for l in &g.labels{if g.title.as_ref().is_some_and(|t|t.id==l.id)||groups.iter().any(|x|x.r.id!=g.r.id&&enclosed(g.r.b,x.r.b)&&x.title.as_ref().is_some_and(|t|t.id==l.id)){continue;}let row=result.entry(l.text.clone()).or_default();if !row.iter().any(|x|x.id==l.id){row.push(l.clone());}}result}
fn object_witnesses(labels:&[Label],regions:&[Region],g:&Group)->(usize,Vec<Value>){let mut seen=BTreeSet::new();let mut rows=Vec::new();for l in labels{let mut possible=regions.iter().filter(|r|r.scope==l.scope&&enclosed(g.r.b,r.b)&&contains(r.b,l.point)).collect::<Vec<_>>();possible.sort_by(|a,b|area(a.b).total_cmp(&area(b.b)));let Some(r)=possible.first()else{continue;};if possible.get(1).is_some_and(|x|(area(x.b)-area(r.b)).abs()<1e-8)||!seen.insert(r.id.clone()){continue;}rows.push(json!({"actualOriginalTextLabel":l.source,"actualDistinctSmallestContainingProjectedRegion":r.source,"conditionalDepictedObjectAssociation":true}));}(seen.len(),rows)}
#[derive(Clone)]struct Edge{id:String,from:String,to:String,directed:bool,source:Value}
fn edges(scene:&Value)->Vec<Edge>{let mut out=Vec::new();for (id,r)in scene["relations"].as_object().into_iter().flatten(){let kind=r["sourceRelation"].as_str().unwrap_or("");let direction=match kind{"source-conditional-directed-connection"|"observed_arrow_shape_connection_hypothesis_not_causality"=>Some(true),"source-conditional-undirected-connection"=>Some(false),_=>None};let Some(directed)=direction else{continue;};let(Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str())else{continue;};if r["sourceFacts"].as_array().is_none_or(|x|x.is_empty())||!valid(&scene["occurrences"][a])||!valid(&scene["occurrences"][b])||scope(&scene["occurrences"][a])!=scope(&scene["occurrences"][b]){continue;}out.push(Edge{id:id.clone(),from:a.into(),to:b.into(),directed,source:r.clone()});}out}
/// A source-network operation must compute the requested paths, not list
/// nearby edges. Bind original name mentions to the complete glyph lattice
/// of each exact source frame, keeping ambiguous distinct frames separate.
#[derive(Clone)]
struct NetworkFrame{name:String,node:u64,scope:String,readings:Vec<Value>,coverage:Value}
#[derive(Clone)]struct NetworkReference{id:String,name:String,witness:Value}
fn network_frames(scene:&Value)->BTreeMap<String,NetworkFrame>{
 let mut out=BTreeMap::new();
 for(id,o)in scene["occurrences"].as_object().into_iter().flatten(){
  if !valid(o){continue;}
  for a in o["sourceAttributes"].as_array().into_iter().flatten(){
   let n=&a["actualOriginalPixelDiagramFramedRegion"];
   let Some(node)=n["nodeId"].as_u64()else{continue;};
   let Some(root)=o["sourceRoot"].as_str()else{continue;};
   if o["sourceNode"]!=format!("{root}:direct-pixel-diagram-node:{node}")||a["actualOriginalSourceRasterSha256"]!=o["scope"]["pin"]{continue;}
   let lines=n["conditionalSourceNodeLabelEvidence"].as_array().map(Vec::as_slice).unwrap_or(&[]);
   let readings=n["actualSourceRegionLocalTextHierarchy"]["conditionalPrimaryReadingUnit"].as_array().into_iter().flatten().filter_map(|i|i.as_u64().and_then(|i|lines.get(i as usize))).filter(|r|r["actualLabelCropInkSha256"].is_string()&&r["conditionalGlyphSequenceEvidence"].is_object()).map(|r|r["conditionalGlyphSequenceEvidence"].clone()).collect::<Vec<_>>();
   let name=a["actualConditionalOriginalPixelGlyphText"].as_str().filter(|x|!x.trim().is_empty()).map(str::to_owned).unwrap_or_else(||format!("source region {node}"));
   out.insert(id.clone(),NetworkFrame{name,node,scope:scope(o),readings,coverage:a["actualOriginalDiagramConnectorCoverage"].clone()});break;
  }
 }out
}
fn bind_network_reference(frames:&BTreeMap<String,NetworkFrame>,name:&str,work:&mut u64,memory:u64,c:&AtomicBool)->Result<Option<NetworkReference>,String>{
 let chars=name.chars().filter(|x|x.is_alphanumeric()).count();
 if chars==0{return Ok(None);}
 let mut found=Vec::new();
 for(id,f)in frames{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source network reference".into());}
  // A single primary reading unit has an exact independently observed
  // crop. A multi-line name is not collapsed into its first word.
  if f.readings.len()!=1{continue;}
  let g=&f.readings[0];let lattices=control_perception_core::source_lattice_alignment::from_text_evidence(g);
  let mut matches=Vec::new();
  for l in &lattices{
   let Some(cost)=control_perception_core::source_lattice_alignment::alignment_work(l,name)else{continue;};
   let Some(bytes)=control_perception_core::source_lattice_alignment::alignment_memory(l,name,true)else{return Ok(None);};
   if cost>*work||bytes>memory{return Ok(None);}*work-=cost;
   if let Some(alignment)=control_perception_core::source_lattice_alignment::align_with_grant(l,name,memory,cost){
    if alignment.unsupported==0&&alignment.supported==chars&&alignment.source_skipped==0&&alignment.source_start==0&&alignment.source_end==l.glyphs.len()&&alignment.score>=0.72{
     matches.push(control_perception_core::source_lattice_alignment::alignment_evidence(&alignment));
    }
   }
  }
  if !matches.is_empty(){found.push(NetworkReference{id:id.clone(),name:name.to_owned(),witness:json!({"actualOriginalSourceOccurrenceId":id,"actualOriginalNetworkMention":name,"actualOriginalGlyphSequenceDigest":asterion_store::persistence::hash(g.to_string().as_bytes()),"actualFullOriginalRoleGlyphLatticeAlternatives":matches,"actualQueryPhraseNotEstablishedDecodedText":true})});}
 }
 // No ranking of two equal printed names into an invented identity.
 Ok(if found.len()==1{found.pop()}else{None})
}
/// Join original document and objective role names to the complete current
/// original pixel-frame lattice. Geometry supplies canonical node identity
/// and edges; text supplies exact candidate labels, never an invented path.
fn document_bound_pixel_quantity_networks(s:&Interaction,scene:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<(String,Vec<source_quantity_constraint_graph::Node>,Vec<source_quantity_constraint_graph::Edge>)>,String>{
 use source_quantity_constraint_graph::{Node,Edge as QuantityEdge};
 if scene["actualOrdinarySharedPerceptualSourceAcquisition"]["actualSourceGraphNotAdmittedOrInsufficient"]!=false{return Ok(vec![]);}
 let docs=s.evidence.explanatory_prose_document_refs()?;if docs.is_empty(){return Ok(vec![]);}
 let all=network_frames(scene);if all.is_empty(){return Ok(vec![]);}
 let mut names=BTreeMap::<String,Vec<Value>>::new();let mut work=grant["work"].as_u64().unwrap_or(10000)/4;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8;
 let mut collect=|root:&str,sha:&str,scope:&str,text:&str|->Result<(),String>{
  let mut start=None;let mut spans=Vec::new();for(i,ch)in text.char_indices(){if ch.is_alphanumeric()||ch=='_'{if start.is_none(){start=Some(i);}}else if let Some(a)=start.take(){spans.push((a,i));}}if let Some(a)=start{spans.push((a,text.len()));}
  for(a,z)in spans{if c.load(Ordering::Acquire){return Err("E_CANCELLED: current document pixel role candidates".into());}if work==0{return Ok(());}work-=1;let raw=&text[a..z];if raw.chars().count()<2||!raw.chars().any(char::is_alphabetic){continue;}names.entry(raw.to_lowercase()).or_default().push(json!({"actualOriginalSourceRoot":root,"actualOriginalSourceSha256":sha,"actualOriginalSelectedScopeDigest":scope,"actualOriginalSourceByteSpan":[a,z],"actualOriginalSourceText":raw,"actualOriginalSourceByteSha256":asterion_store::persistence::hash(raw.as_bytes())}));}Ok(())
 };
 for(root,pin,scope,text)in docs{collect(root,pin,&scope,text)?;}collect(&s.source,&asterion_store::persistence::hash(s.text.as_bytes()),"current-original-owner-objective",&s.text)?;drop(collect);
 if work==0{return Ok(vec![]);}
 let scopes=all.values().map(|f|f.scope.clone()).collect::<BTreeSet<_>>();let source_edges=edges(scene);let live=s.evidence.roots().map(str::to_owned).collect::<BTreeSet<_>>();
 let exact_refs=|refs:&Value|refs.as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|{
  let(Some(root),Some(id),Some(d))=(r["sourceRoot"].as_str(),r["sourceFactId"].as_str(),r["sourceFactDigest"].as_str())else{return false;};
  live.contains(root)&&s.evidence.original_visual_fact_proofs(id,&BTreeSet::from([root.to_owned()]),s.time).iter().any(|(r,p)|r==root&&p==d)
 }));
 let mut out=Vec::new();
 for scope in scopes{
  let frames=all.iter().filter(|(_,f)|f.scope==scope).map(|(id,f)|(id.clone(),f.clone())).collect::<BTreeMap<_,_>>();
  if frames.is_empty(){continue;}
  let mut matched=BTreeMap::<String,BTreeMap<String,Value>>::new();
  for(name,witnesses)in &names{
   if work==0{return Ok(out);}let Some(binding)=bind_network_reference(&frames,name,&mut work,memory,c)?else{continue;};
   matched.entry(binding.id.clone()).or_default().insert(name.clone(),json!({"actualCurrentSourceLabelTextWitnesses":witnesses,"actualOriginalSourcePixelGlyphBinding":binding.witness}));
  }
  if work==0{return Ok(out);}
  let labels=matched.into_iter().filter_map(|(id,mut options)|if options.len()==1{options.pop_first().map(|(name,witness)|(id,(name,witness)))}else{None}).collect::<BTreeMap<_,_>>();
  if labels.len()<2{continue;}
  let mut edges=Vec::new();let mut used=BTreeSet::<String>::new();let mut invalid=false;
  for e in &source_edges{
   if !frames.contains_key(&e.from)||!frames.contains_key(&e.to){continue;}
   if !e.directed||super::visual_context_graph::original_connector_direction(&e.source,&scene["occurrences"][&e.from],&scene["occurrences"][&e.to])!=Some(true)||!exact_refs(&e.source["sourceFacts"]){invalid=true;break;}
   used.insert(e.from.clone());used.insert(e.to.clone());
   edges.push(QuantityEdge{from:e.from.clone(),to:e.to.clone(),evidence:json!({"actualOriginalSourceRelationId":e.id,"actualSourceOccurrenceIds":[e.from,e.to],"actualExactOriginalSourceRelationDigest":asterion_store::persistence::hash(e.source.to_string().as_bytes()),"actualOriginalSourceRelation":{"id":e.id,"from":e.from,"to":e.to,"sourceRelation":e.source["sourceRelation"],"sourceFacts":e.source["sourceFacts"]},"actualKnownDirectionInOriginalRepresentation":true,"physicalDependencyOrFlowEstablished":false})});
  }
  if invalid||edges.is_empty(){continue;}
  used.extend(labels.keys().cloned());
  let mut nodes=Vec::new();let mut root=None::<String>;
  for id in &used{
   let f=&frames[id];let o=&scene["occurrences"][id];let Some(r)=o["sourceRoot"].as_str().filter(|r|live.contains(*r))else{invalid=true;break;};
   if root.as_ref().is_some_and(|v|v!=r)||!exact_refs(&o["sourceFacts"]){invalid=true;break;}root=Some(r.to_owned());
   let coverage=&f.coverage;let unresolved=coverage["actualOriginalCompetingAxisTerminalSets"].as_array().into_iter().flatten().chain(coverage["actualOriginalCompetingInkTerminalSets"].as_array().into_iter().flatten()).any(|row|row.as_array().into_iter().flatten().filter_map(Value::as_u64).any(|n|n==f.node));
   if coverage["actualOriginalAxisSearchResourceDeferred"]!=false||coverage["actualOriginalGeodesicDeferredComponents"]!=0||coverage["actualOriginalGeodesicDeferredReceipts"]!=0||unresolved{invalid=true;break;}
   let label=labels.get(id).map(|(name,_)|name.to_owned()).unwrap_or_default();
   nodes.push(Node{id:id.clone(),label,evidence:json!({"actualOriginalSourceOccurrenceId":id,"actualOriginalCanonicalSourceOccurrence":o,"actualOriginalSourceFactReferences":o["sourceFacts"],"actualCurrentDocumentOrObjectiveSourceLabelBinding":labels.get(id).map(|(_,w)|w),"actualOriginalCompleteLocalConnectorObservation":true,"actualSourceRoleLabelNotPhysicalIdentity":true})});
  }
  if !invalid{if let Some(root)=root{out.push((root,nodes,edges));}}
 }
 Ok(out)
}

fn directed_network_routes(scene:&Value,frames:&BTreeMap<String,NetworkFrame>,edges:&[Edge],start:&NetworkReference,end:&NetworkReference,work:&mut u64,c:&AtomicBool)->Result<Option<Vec<(Vec<String>,Vec<String>)>>,String>{
 if start.id==end.id||frames[&start.id].scope!=frames[&end.id].scope{return Ok(None);}
 let mut adj=BTreeMap::<String,BTreeMap<String,String>>::new();
 for e in edges{
  if !e.directed||!frames.contains_key(&e.from)||!frames.contains_key(&e.to)||frames[&e.from].scope!=frames[&start.id].scope||frames[&e.to].scope!=frames[&start.id].scope{continue;}
  if super::visual_context_graph::original_connector_direction(&e.source,&scene["occurrences"][&e.from],&scene["occurrences"][&e.to])!=Some(true){continue;}
  adj.entry(e.from.clone()).or_default().entry(e.to.clone()).or_insert_with(||e.id.clone());
 }
 let mut stack=vec![(vec![start.id.clone()],Vec::<String>::new())];let mut routes=Vec::new();
 while let Some((nodes,proofs))=stack.pop(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original source directed network traversal".into());}
  if *work==0{return Ok(None);}*work-=1;
  let Some(last)=nodes.last()else{continue;};
  if last==&end.id{routes.push((nodes,proofs));continue;}
  for(next,edge)in adj.get(last).into_iter().flatten(){
   if nodes.contains(next){continue;}if *work==0{return Ok(None);}*work-=1;
   let mut path=nodes.clone();path.push(next.clone());let mut proof=proofs.clone();proof.push(edge.clone());stack.push((path,proof));
  }
 }
 routes.sort();routes.dedup();Ok(Some(routes))
}
fn original_route_operands(clause:&str)->Option<(String,String)>{
 let tokens=words(clause);
 let operation=tokens.iter().any(|w|matches!(w.as_str(),"route"|"routes"|"path"|"paths"|"trajectory"|"trajectories"));
 if !operation||tokens.iter().any(|w|matches!(w.as_str(),"without"|"except"|"avoid"|"excluding"|"through"|"via"|"not")){return None;}
 let from=tokens.iter().position(|v|v=="from")?;let to=tokens.iter().enumerate().skip(from+1).find(|(_,v)|v.as_str()=="to")?.0;
 let start=tokens.get(from+1..to)?.join(" ");let tail=tokens.get(to+1..)?;
 let end=tail.iter().position(|v|matches!(v.as_str(),"in"|"on"|"within"|"shown"|"according")).unwrap_or(tail.len());
 let end=tail[..end].join(" ");
 (!start.is_empty()&&!end.is_empty()).then_some((start,end))
}
fn source_network_answer(scene:&Value,edges:&[Edge],local:&str,objective:&str,grant:&Value,c:&AtomicBool)->Result<Option<(String,Vec<Value>)>,String>{
 let frames=network_frames(scene);if frames.is_empty(){return Ok(None);}
 let mut work=grant["work"].as_u64().unwrap_or(10000)/6;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8;
 let mut route_scope=original_route_operands(local);let local_route=route_scope.is_some();
 let query=words(local);
 if route_scope.is_none(){
  // Refer to the unique previously specified route family in the same
  // original objective, never an arbitrary pair of nearby labels.
  if !query.iter().any(|v|matches!(v.as_str(),"connected"|"connection"))||!query.windows(2).any(|p|matches!(p[0].as_str(),"those"|"these"|"the")&&matches!(p[1].as_str(),"routes"|"paths")){return Ok(None);}
  let scopes=objective.split_inclusive(['.','?','!',';']).filter_map(original_route_operands).collect::<BTreeSet<_>>();
  if scopes.len()!=1{return Ok(None);}route_scope=scopes.into_iter().next();
 }
 let Some((a,b))=route_scope else{return Ok(None);};
 let Some(start)=bind_network_reference(&frames,&a,&mut work,memory,c)?else{return Ok(None);};
 let Some(end)=bind_network_reference(&frames,&b,&mut work,memory,c)?else{return Ok(None);};
 let Some(routes)=directed_network_routes(scene,&frames,edges,&start,&end,&mut work,c)?else{return Ok(None);};
 let mut witness=vec![start.witness.clone(),end.witness.clone()];
 let route_names=|id:&str|if id==start.id{start.name.to_uppercase()}else if id==end.id{end.name.to_uppercase()}else{frames[id].name.clone()};
 let route_rows=routes.iter().map(|(nodes,relations)|json!({"actualOriginalSourceOccurrenceIds":nodes,"actualOriginalSourceRelationIds":relations,"actualOriginalConditionalRouteNames":nodes.iter().map(|id|route_names(id)).collect::<Vec<_>>(),"actualDirectedSourceRoute":true})).collect::<Vec<_>>();
 if local_route{
  // Report all admitted simple routes, not only the first shortest one;
  // no assumed requested count can change the computed inventory.
  let surface=if routes.is_empty(){format!("No directed route from {} to {} was established in the admitted original connectors.",start.name.to_uppercase(),end.name.to_uppercase())}else{
   let paths=routes.iter().map(|(nodes,_)|nodes.iter().map(|id|route_names(id)).collect::<Vec<_>>().join(" → ")).collect::<Vec<_>>();
   format!("The original diagram supports {} directed route{}:\n{}.",paths.len(),if paths.len()==1{""}else{"s"},paths.join("\n"))
  };
  witness.push(json!({"actualOriginalSourceDirectedRouteInventory":route_rows,"actualCompleteAdmittedSimplePathEnumeration":true,"actualOriginalSourceGraphNotPhysicalFlow":true}));
  return Ok(Some((surface,witness)));
 }
 if routes.is_empty(){return Ok(None);}
 let Some(connected)=query.iter().position(|v|matches!(v.as_str(),"connected"|"connection"))else{return Ok(None);};
 let prefix=&query[..connected];let name=prefix.iter().skip_while(|v|matches!(v.as_str(),"is"|"are"|"was"|"were"|"does"|"do"|"the")).cloned().collect::<Vec<_>>().join(" ");
 let Some(other)=bind_network_reference(&frames,&name,&mut work,memory,c)?else{return Ok(None);};
 if frames[&other.id].scope!=frames[&start.id].scope{return Ok(None);}
 let route_nodes=routes.iter().flat_map(|(n,_)|n.iter().cloned()).collect::<BTreeSet<_>>();
 let mut adjacent=BTreeMap::<String,BTreeSet<String>>::new();let mut refs=BTreeSet::new();
 for e in edges{if !frames.contains_key(&e.from)||!frames.contains_key(&e.to)||frames[&e.from].scope!=frames[&other.id].scope||frames[&e.to].scope!=frames[&other.id].scope{continue;}
  if super::visual_context_graph::original_connector_direction(&e.source,&scene["occurrences"][&e.from],&scene["occurrences"][&e.to]).is_none(){continue;}adjacent.entry(e.from.clone()).or_default().insert(e.to.clone());adjacent.entry(e.to.clone()).or_default().insert(e.from.clone());refs.insert(e.id.clone());
 }
 let mut reached=BTreeSet::from([other.id.clone()]);let mut frontier=vec![other.id.clone()];
 while let Some(id)=frontier.pop(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original route connectivity".into());}if work==0{return Ok(None);}work-=1;for n in adjacent.get(&id).into_iter().flatten(){if reached.insert(n.clone()){frontier.push(n.clone());}}}
 let hit=reached.iter().any(|id|route_nodes.contains(id));
 let coverage=&frames[&other.id].coverage;
 let reached_nodes=reached.iter().map(|id|frames[id].node).collect::<BTreeSet<_>>();
 let competing=coverage["actualOriginalCompetingAxisTerminalSets"].as_array().into_iter().flatten().chain(coverage["actualOriginalCompetingInkTerminalSets"].as_array().into_iter().flatten()).any(|row|row.as_array().into_iter().flatten().filter_map(Value::as_u64).any(|id|reached_nodes.contains(&id)));
 let closed=scene["actualOrdinarySharedPerceptualSourceAcquisition"]["actualSourceGraphNotAdmittedOrInsufficient"]==false&&coverage["actualOriginalAxisSearchResourceDeferred"]==false&&coverage["actualOriginalGeodesicDeferredComponents"]==0&&coverage["actualOriginalGeodesicDeferredReceipts"]==0&&!competing;
 let surface=if hit{format!("{} is connected to at least one of those depicted routes.",other.name.to_uppercase())}else if closed{format!("{} is not connected to either of those depicted routes; no original connector or unresolved terminal reaches its component.",other.name.to_uppercase())}else{format!("No admitted original connector links {} to those routes, but unresolved source geometry prevents establishing disconnection.",other.name.to_uppercase())};
 witness.push(other.witness);witness.push(json!({"actualOriginalSourceDirectedRouteInventory":route_rows,"actualOriginalSourceOccurrenceIds":reached,"actualOriginalSourceRelationIds":refs,"actualOriginalQueriedComponentTouchesRoute":hit,"actualOriginalConnectorCoverage":coverage,"actualOriginalDisconnectedDepictedComponentEstablished":!hit&&closed,"actualOriginalSourceGraphNotPhysicalFlow":true}));
 Ok(Some((surface,witness)))
}
fn witness_ids(v:&Value,occ:&mut BTreeSet<String>,rels:&mut BTreeSet<String>){match v{Value::Array(a)=>for x in a{witness_ids(x,occ,rels)},Value::Object(o)=>{for k in ["actualOriginalSourceOccurrenceId","actualSourceCentralOccurrence","actualNearestProjectedParentBoundary"]{if let Some(id)=v[k].as_str(){occ.insert(id.into());}}for k in ["actualSourceOccurrenceIds","actualBoundSourceOccurrenceIds","actualOriginalSourceOccurrenceIds"]{for id in v[k].as_array().into_iter().flatten().filter_map(Value::as_str){occ.insert(id.into());}}for k in ["actualOriginalSourceRelationId"]{if let Some(id)=v[k].as_str(){rels.insert(id.into());}}for k in ["actualOriginalSourceRelationIds","actualSourceRelationIds"]{for id in v[k].as_array().into_iter().flatten().filter_map(Value::as_str){rels.insert(id.into());}}if v["sourceRelation"].is_string(){if let Some(id)=v["id"].as_str(){rels.insert(id.into());}for k in ["from","to"]{if let Some(id)=v[k].as_str(){occ.insert(id.into());}}}for x in o.values(){witness_ids(x,occ,rels);}},_=>{}}}
fn section(need:Need,clause:&Clause,text:String,witnesses:Value,status:&str)->Value{let mut occ=BTreeSet::new();let mut rels=BTreeSet::new();witness_ids(&witnesses,&mut occ,&mut rels);json!({"actualOriginalObjectiveSpan":[clause.start,clause.end],"actualOriginalObjectiveClause":clause.text,"actualOriginalObjectiveClauseSha256":asterion_store::persistence::hash(clause.text.as_bytes()),"actualAcquiredObligationKind":kind(need),"actualNativeClauseMeaning":clause.native,"actualOriginalClauseStructuralEvidence":clause.structure,"actualOriginalOperationConceptEvidence":clause.qualified.get(&need),"actualOriginalNegativeDirectiveConstraint":clause.negative,"actualOriginalModifierObligations":clause.modifiers,"actualIntentAdmissionQualification":if clause.qualified.contains_key(&need){"source-structural-lexical-operation-candidate"}else{"provisional-surface-operation-unresolved"},"actualSourceObligationState":if !clause.qualified.contains_key(&need)&&status=="source-qualified"{"provisional-intent-unresolved"}else{status},"actualEvidenceQualification":if status=="unresolved"{"unresolved"}else if need==Need::Semantics{"source-limits"}else if need==Need::Count{"measured-source-occurrence-count-conditional-object-assignment"}else{"conditional-source-interpretation-with-original-measurements"},"answerText":text,"actualSelectedSourceOccurrenceIds":occ,"actualSelectedSourceRelationIds":rels,"actualOriginalSourceWitnesses":witnesses,"physicalWorldTruthEstablished":false})}
fn answer_section(n:Need,cl:&Clause,scene:&Value,groups:&[Group],labels:&[Label],regions:&[Region],edges:&[Edge],objective:&str,grant:&Value,c:&AtomicBool)->Result<Value,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: multi-obligation original visual interpretation".into());}if cl.negative&&n!=Need::Semantics{return Ok(section(n,cl,"The original negative directive constrains this operation; it is retained rather than converted to positive execution or a positive source conclusion.".into(),json!([]),"negative-constraint-retained"));}let local=&cl.text;let mut targets=group_candidates(groups,local);if targets.is_empty(){targets=group_candidates(groups,objective);}let mut text=String::new();let mut evidence=Vec::new();let mut status="source-qualified";
 match n{
 Need::Measure=>{let (t,w,qualified)=source_visual_measurement::answer(scene,cl,grant,c)?;text=t;evidence=w;status=if qualified{"source-qualified"}else{"unresolved"};}
 Need::Hierarchy|Need::Overview=>{let chosen=groups.iter().filter(|g|g.title.is_some()||g.parent.is_some()).collect::<Vec<_>>();if chosen.is_empty(){status="unresolved";text="No sufficiently supported nested original-source boundary was admitted.".into();}else{for g in chosen{let name=group_name(g);let parent=g.parent.as_ref().and_then(|id|heading_region(groups,id)).map(group_name);let count=g.labels.iter().map(|l|&l.id).collect::<BTreeSet<_>>().len();if let Some(p)=parent{text.push_str(&format!("• {name} is projected inside {p} ({count} source label occurrence(s)).\n"));}else{text.push_str(&format!("• {name} is an outer projected boundary ({count} source label occurrence(s)).\n"));}evidence.push(group_proof(scene,g));}text.push_str("This is original source geometry and inferred heading association, not proof of physical containment.");}}
 Need::Outside=>{let roots=if targets.is_empty(){groups.iter().filter(|g|g.parent.is_none()).collect::<Vec<_>>()}else{targets.iter().filter(|g|!targets.iter().any(|x|x.r.id!=g.r.id&&enclosed(x.r.b,g.r.b))).copied().collect()};for g in roots{let outside=labels.iter().filter(|l|l.scope==g.r.scope&&!contains(g.r.b,l.point)).collect::<Vec<_>>();if outside.is_empty(){continue;}text.push_str(&format!("Outside the projected boundary labelled {}: {}.\n",group_name(g),outside.iter().map(|l|l.text.as_str()).collect::<Vec<_>>().join(", ")));evidence.push(json!({"actualBoundary":group_proof(scene,g),"actualOutsideOriginalSourceLabelWitnesses":outside.iter().map(|l|&l.source).collect::<Vec<_>>() }));}if evidence.is_empty(){status="unresolved";text="No independently admitted source label can be placed outside the requested boundary.".into();}}
 Need::Compare if cl.qualified.contains_key(&Need::Measure)=>{let (_t,w,qualified)=source_visual_measurement::answer(scene,cl,grant,c)?;let comparisons=w.into_iter().filter(|v|v["actualDerivedDifferenceInterval"].is_array()).collect::<Vec<_>>();if comparisons.is_empty(){text="The requested numerical comparison remains unresolved because compatible source measurements have not been independently established.".into();status="unresolved";}else{for r in &comparisons{let lo=r["actualDerivedDifferenceInterval"][0].as_f64().unwrap_or(0.);let hi=r["actualDerivedDifferenceInterval"][1].as_f64().unwrap_or(0.);text.push_str(&format!("Original compatible source measurement difference [{lo:.5}, {hi:.5}] {}; {}. ",r["actualMeasurementUnit"].as_str().unwrap_or("source units"),r["actualMeasurementComparisonState"].as_str().unwrap_or("source comparison unresolved")));}evidence=comparisons;status=if qualified{"source-qualified"}else{"unresolved"};}}
 Need::Compare|Need::Count=>{let mut selected=targets;if selected.len()<2{let mut repeated=BTreeMap::<Vec<String>,Vec<&Group>>::new();for g in groups{if let Some(t)=&g.title{let key=words(&t.text).into_iter().filter(|x|!x.chars().all(|c|c.is_ascii_digit())).map(|x|stem(&x)).collect::<Vec<_>>();if !key.is_empty(){repeated.entry(key).or_default().push(g);}}}let mut sets=repeated.into_values().filter(|x|x.len()>=2).collect::<Vec<_>>();sets.sort_by_key(|v|std::cmp::Reverse(v.iter().map(|g|relevance(&group_name(g),local)).sum::<usize>()));if let Some(a)=sets.first(){selected=a.clone();}}let quantities=cl.modifiers.iter().filter(|m|m["originalQuantitySignal"]==true).filter_map(|m|m["originalLiteralInteger"].as_u64()).collect::<BTreeSet<_>>();if n==Need::Compare&&quantities.len()==1&&quantities.iter().next().is_some_and(|x|*x!=selected.len()as u64){return Ok(section(n,cl,"The original numeric scope does not uniquely match the admitted source group alternatives. I cannot silently substitute a different number of groups.".into(),json!(selected.iter().map(|g|group_proof(scene,g)).collect::<Vec<_>>()),"unresolved"));}let mut all=BTreeMap::<String,Vec<(String,usize,usize)>>::new();for g in selected.iter().filter(|g|g.title.is_some()){let map=distinct_labels(g,groups);let mut rows=Vec::new();for(name,ls)in map{let(count,objects)=object_witnesses(&ls,regions,g);all.entry(name.clone()).or_default().push((group_name(g),ls.len(),count));rows.push(json!({"actualSourceLabel":name,"actualDistinctOriginalLabelOccurrenceCount":ls.len(),"actualDistinctProjectedRegionCandidates":count,"actualSourceLabelWitnesses":ls.iter().map(|l|&l.source).collect::<Vec<_>>(),"actualConditionalObjectRegionWitnesses":objects}));}evidence.push(json!({"actualComparedBoundary":group_proof(scene,g),"actualSourceLabelCounts":rows}));}if evidence.is_empty(){status="unresolved";text="The requested group members or counts cannot be independently assigned to source boundaries.".into();}else{for (label,rows)in all{let shared=rows.len()>=2;let summary=if n==Need::Compare{rows.iter().map(|(g,_,_)|g.as_str()).collect::<Vec<_>>().join(", ")}else{rows.iter().map(|(g,c,r)|if c==r{format!("{g}: {c} labelled projected object candidate(s)")}else{format!("{g}: {c} original label occurrence(s), {r} distinct region candidate(s)")}).collect::<Vec<_>>().join("; ")};text.push_str(&format!("• {label}{} — {summary}.\n",if shared{" (shared label)"}else{""}));}if n==Need::Count{text.push_str("Counts are scoped to original depicted labels and separately identified projected regions, not running instances or an inventory outside the source.");}else{text.push_str("Shared or differing labels are observed projected group memberships, not independently verified implementation equivalence.");}}}
 Need::Direction=>{if let Some((surface,witnesses))=source_network_answer(scene,edges,local,objective,grant,c)?{
    // This is a scoped, exact source computation, retaining the original
    // intention's provisional status if the surrounding grammar remains
    // unresolved. It never grants physical truth or completes other scopes.
    let mut status="source-qualified";let mut quantifier_proof=Value::Null;
    if n==Need::Direction{let language=cl.qualified.get(&n).into_iter().flatten().flat_map(|x|x["actualNativeOperationReading"]["originalAcquiredRoleWitnesses"].as_array().into_iter().flatten()).find_map(|x|x["sourceLanguage"].as_str()).unwrap_or("und");let inventory=witnesses.iter().find(|x|x["actualCompleteAdmittedSimplePathEnumeration"]==true&&x["actualOriginalSourceDirectedRouteInventory"].is_array());let count=inventory.and_then(|x|x["actualOriginalSourceDirectedRouteInventory"].as_array().map(|a|a.len()as u64));let mut quantifiers=vec![];let mut unresolved=false;
     for m in cl.modifiers.iter().filter(|x|x["originalQuantitySignal"]==true){let token=&m["actualOriginalToken"];let Some(q)=control_language_structure::source_quantification::original_structural_quantifier(token,language)else{unresolved=true;continue;};let kind=q["actualOriginalQuantifierKind"].as_str().unwrap_or("");
      // A cardinal or total scope is fulfilled only by the exhaustive
      // route inventory that actually concerns the original request.
      // An existential comparison is instead answered by the independently
      // measured reachability observation, not by a fabricated count.
      let matched=if kind=="existential-over-original-alternatives"{witnesses.iter().any(|w|w["actualOriginalQueriedComponentTouchesRoute"].is_boolean()&&(w["actualOriginalQueriedComponentTouchesRoute"]==true||w["actualOriginalDisconnectedDepictedComponentEstablished"]==true))}else{count.is_some_and(|v|q["minimum"].as_u64().is_none_or(|n|v>=n)&&q["maximum"].as_u64().is_none_or(|n|v<=n))};
      unresolved|=!matched;quantifiers.push(json!({"actualOriginalStructuralQuantifier":q,"actualExactSourceDirectedRouteCount":count,"actualOriginalQuantifierOutcomeSupported":matched,"actualNoOriginalCardinalitySubstituted":true}));
     }
     if !quantifiers.is_empty()||unresolved{quantifier_proof=json!({"actualOriginalSourceQuantifierProofs":quantifiers,"actualUnsupportedOriginalQuantifierRemainsUnresolved":unresolved});}if unresolved{status="conditional-source-contextual-explanation";}
    }
    let mut row=section(n,cl,surface,json!(witnesses),status);if !quantifier_proof.is_null(){row["actualOriginalSourceQuantifierScopeProof"]=quantifier_proof;}return Ok(row);
 }let mut relevant=Vec::new();for e in edges{let(a,ar)=label_for(&e.from,regions,labels,groups);let(b,br)=label_for(&e.to,regions,labels,groups);let score=relevance(&a,local)+relevance(&b,local);relevant.push((score,e,a,b,ar,br));}relevant.sort_by_key(|x|std::cmp::Reverse(x.0));for(score,e,a,b,ar,br)in relevant{if score==0&&edges.iter().any(|x|{let(a,_)=label_for(&x.from,regions,labels,groups);let(b,_)=label_for(&x.to,regions,labels,groups);relevance(&a,local)+relevance(&b,local)>0}){continue;}text.push_str(&format!("• {a} {} {b}{}.\n",if e.directed{"→"}else{"—"},if e.directed{" (source direction candidate)"}else{" (direction unresolved)"}));evidence.push(json!({"actualOriginalSourceRelation":e.source,"actualOriginalSourceRelationId":e.id,"actualSourceEndpointLabelWitnesses":[ar,br],"actualDirectionConditionallyEstablished":e.directed}));}let mut terminals=BTreeMap::<String,Vec<Value>>::new();for(_,r)in scene["relations"].as_object().into_iter().flatten(){let name=r["sourceRelation"].as_str().unwrap_or("");if !matches!(name,"source-connector-first-candidate-terminal"|"source-connector-second-candidate-terminal"|"source-conditional-first-connector-terminal"|"source-conditional-second-connector-terminal"){continue;}let(Some(a),Some(b))=(r["from"].as_str(),r["to"].as_str())else{continue;};let(label,w)=label_for(b,regions,labels,groups);terminals.entry(a.into()).or_default().push(json!({"actualOriginalSourceRelation":r,"actualSourceTerminalCandidateLabel":label,"actualOriginalSourceEndpointLabelWitnesses":w}));}for (connector,rs)in terminals{let names=rs.iter().filter_map(|x|x["actualSourceTerminalCandidateLabel"].as_str()).filter(|name|relevance(name,local)>0).collect::<BTreeSet<_>>();if names.is_empty(){continue;}let represented=rs.iter().filter_map(|x|x["actualOriginalSourceRelation"]["to"].as_str()).collect::<BTreeSet<_>>();let exact=edges.iter().any(|e|e.directed&&represented.contains(e.from.as_str())&&represented.contains(e.to.as_str()));if !exact{ text.push_str(&format!("• Additional connector terminal alternatives involving {} remain unresolved; no direction between those named roles is asserted.\n",names.into_iter().collect::<Vec<_>>().join(", ")));evidence.push(json!({"actualOriginalSourceOccurrenceId":connector,"actualOriginalCompetingConnectorTerminalWitnesses":rs,"conditionalEndpointAssignmentUnresolved":true}));}}if evidence.is_empty(){status="unresolved";text="No independently admitted connector endpoints establish the requested source direction.".into();}else{text.push_str("These are original connector observations. Unresolved or omitted endpoints do not establish that a connection is absent.");}}
 Need::Consequence=>{status="unresolved";text="The requested structural consequence has no independently complete directed source-network computation in the currently admitted evidence. A nearby label or raw connector degree cannot establish an interrupted or surviving functional path.".into();evidence.push(json!({"actualOriginalUnqualifiedConnectorAlternatives":edges.iter().filter(|e|e.directed).map(|e|&e.source).collect::<Vec<_>>(),"actualDirectedSourceConsequenceRemainsUnresolved":true}));}
 Need::Semantics=>{text="Original printed labels, visible geometry, source connector endpoint candidates and their admitted direction are separate evidence. Line styles, grouping, and arrow direction do not independently establish a causal or operational meaning. Without an explicit source legend or separately verified documentation I cannot assign a meaning to a stroke style, infer hidden components, or predict actual system behaviour.".into();evidence.extend(labels.iter().filter(|l|terms(&l.text).contains("legend")).map(|l|l.source.clone()));status="source-limited";}
 }
 Ok(section(n,cl,text,evidence.into(),status))
}
/// Direct ordinary source route: independently acquire and address all
/// expressed operation families, including explicit unknowns. A successful
/// single path is not a successful compound request.
/// Reuse original-source pure obligation explanation before host review. No
/// Interaction, language-model output or durable context is introduced here.
pub(super) fn candidate_sections(scene:&Value,objective:&str,grounding:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<(Value,String)>,String>{
 let labels=source_labels(scene);let regions=regions(scene);let groups=make_groups(&regions,&labels,c)?;let edges=edges(scene);let mut out=Vec::new();let mut remaining=grant["work"].as_u64().unwrap_or(10000)/6;
 for r in grounding["actualNativeOperationReadings"].as_array().into_iter().flatten(){let Some(ps)=span(&r["originalPredicateSpan"])else{continue;};let mut p=ps;for v in r["actualOriginalScope"]["sourceSpans"].as_array().into_iter().flatten().filter_map(span){p.0=p.0.min(v.0);p.1=p.1.max(v.1);}let Some(text)=objective.get(p.0..p.1)else{continue;};let mut cl=Clause{start:p.0,end:p.1,text:text.into(),needs:BTreeSet::new(),native:Value::Null,qualified:BTreeMap::new(),structure:json!([r]),negative:r["actualOriginalNegativeDirective"]==true,modifiers:r["actualOriginalModifierObligations"].as_array().cloned().unwrap_or_default()};
  for op in r["candidateOperations"].as_array().into_iter().flatten(){let Some(id)=op["operationId"].as_str()else{continue;};let Some(n)=need_for(id)else{continue;};let role_proof=[r["uniquePredicateOperationReading"].as_str(),r["actualUniqueJointSourceScopeCandidate"].as_str()].contains(&Some(id))&&op["originalAcquiredRoleWitnesses"].as_array().into_iter().flatten().any(|w|w["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|x|!x.is_empty()));if requested_operation_role(n,r,op,&grounding["actualOriginalSourceStructuralContract"],role_proof){cl.needs.insert(n);cl.qualified.entry(n).or_default().push(json!({"actualOriginalNativeOperationScope":r,"actualOriginalNativeOperationCandidate":op,"actualNativeOperationReading":op}));}}
  for n in cl.needs.iter().copied(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: candidate original source obligation composition".into());}if remaining==0{out.push((json!({"actualOriginalObjectiveSpan":[cl.start,cl.end],"actualOriginalNativeOperationScope":r,"actualAcquiredObligationKind":kind(n),"actualSourceObligationState":"resource-deferred-before-host-review","actualCandidateSourceOnly":true}),"A requested source operation remains resource-deferred.".into()));continue;}remaining-=1;let mut row=answer_section(n,&cl,scene,&groups,&labels,&regions,&edges,objective,grant,c)?;row["actualCandidateSourceOnly"]=json!(true);row["existingHostSourceReviewRequiredBeforeSharedGoalDialogueAdmission"]=json!(true);let text=row["answerText"].as_str().unwrap_or("Source operation unresolved.").to_owned();out.push((row,text));}
 }Ok(out)
}
/// The same requested-content/primary-scope contract as the shared
/// executive. Sentence fragments or overlapping lexical operation
/// candidates are not independent requested outcomes merely because a
/// specialist can discuss them.
fn required_original_scopes(s:&Interaction,contract:&Value)->BTreeMap<(usize,usize),bool>{
 let structural=&contract["actualOriginalStructuralObligationContract"];if structural["originalObjective"]!=s.text||structural["originalSha256"]!=asterion_store::persistence::hash(s.text.as_bytes()){return BTreeMap::new();}
 let rows=structural["candidateObligations"].as_array().map(Vec::as_slice).unwrap_or(&[]);let requested=if contract["actualOriginalRetainedQuantityScopeCarrier"]==true{control_language_structure::discourse::read_only_requested_content_hypotheses(structural)}else{control_language_structure::discourse::read_only_requested_focus_scopes(structural)};let mut scopes=BTreeMap::new();
 let mut all_rows=rows.iter().filter(|r|r["negativeDirectiveSignal"]==true).cloned().collect::<Vec<_>>();all_rows.extend(requested);
 for row in &all_rows{if row["actualContainedOriginalReadOnlyFocusModifier"]["actualRetainedConditionalContextOnly"]==true&&row["negativeDirectiveSignal"]!=true{continue;}let negative=row["negativeDirectiveSignal"]==true;let primary=crate::cognition::workspace::source_requested_operation::primary_scope(row,rows);if !(negative||row["parentRelation"]=="advcl"||primary||row["actualReadOnlyCompetingSourceRequestHypothesis"]==true){continue;}
  let mut spans=row["sourceSpans"].as_array().into_iter().flatten().filter_map(span).collect::<Vec<_>>();if let Some(p)=span(&row["predicateSpan"]){spans.push(p);}let(Some(a),Some(b))=(spans.iter().map(|p|p.0).min(),spans.iter().map(|p|p.1).max())else{continue};if s.text.get(a..b).is_some(){scopes.entry((a,b)).and_modify(|v|*v|=negative).or_insert(negative);}
 }scopes
}
fn reconciled_dependent_original_scope(contract:&Value,p:(usize,usize))->bool{
 contract["actualOriginalAlternativeReadOnlyFocusScopes"].as_array().into_iter().flatten().flat_map(|r|r["actualReadOnlyCompositionalArgumentScopeAlternatives"].as_array().into_iter().flatten()).any(|r|{
  if r["actualSelectedCoherentMatrixReading"]!=true||r["actualIndependentRequestForceAbsent"]!=true||r["actualOriginalDependentContentNotDiscarded"]!=true||r["externalEffectsAuthorized"]!=false{return false;}
  if span(&r["actualDependentOriginalPredicateSpan"])==Some(p){return true;}
  let content=&r["actualOriginalCompetingDependentContent"];let spans=content["sourceSpans"].as_array().into_iter().flatten().filter_map(span).collect::<Vec<_>>();spans.iter().map(|x|x.0).min().zip(spans.iter().map(|x|x.1).max())==Some(p)
 })
}
fn retain_independent_source_clauses(clauses:&mut Vec<Clause>,contract:&Value){clauses.retain(|cl|cl.negative||!reconciled_dependent_original_scope(contract,(cl.start,cl.end)));}
fn explicit_compound_scope(cl:&Clause)->bool{cl.structure.as_array().into_iter().flatten().any(|r|r["actualCompoundSourceRecoveryScope"]==true&&span(&r["actualOriginalCompoundClauseSpan"])==Some((cl.start,cl.end)))}
fn required_clause(cl:&Clause,scope:&BTreeMap<(usize,usize),bool>)->bool{scope.is_empty()||scope.contains_key(&(cl.start,cl.end))||explicit_compound_scope(cl)}
fn admit_required_original_scopes(s:&Interaction,clauses:&mut Vec<Clause>,contract:&Value){
 let scopes=required_original_scopes(s,contract);for((a,b),negative)in scopes{if let Some(existing)=clauses.iter_mut().find(|cl|(cl.start,cl.end)==(a,b)){existing.negative|=negative;continue;}let Some(raw)=s.text.get(a..b)else{continue};clauses.push(Clause{start:a,end:b,text:raw.into(),needs:BTreeSet::new(),native:Value::Null,qualified:BTreeMap::new(),structure:json!([]),negative,modifiers:vec![]});}
 clauses.sort_by_key(|cl|(cl.start,cl.end));
}
pub(super) struct Prepared{clauses:Vec<Clause>,contract:Value}
pub(super) fn prepare(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<Prepared,String>{
 let mut clauses=clauses(&s.text);let contract=acquire_structure(s,&mut clauses,grant,c)?;retain_independent_source_clauses(&mut clauses,&contract);admit_required_original_scopes(s,&mut clauses,&contract);let required=required_original_scopes(s,&contract);
 // Spend actual native parser resources on the independently requested
 // original scopes, not the overlapping lexical/sentence candidates. A
 // compound request no longer becomes wholly unrecognized because an
 // arbitrary minimum share was not met.
 let mut parse_budget=grant["work"].as_u64().unwrap_or(10000)/3;let order=clauses.iter().enumerate().filter(|(_,cl)|required_clause(cl,&required)&&!cl.negative&&cl.native.is_null()).map(|(i,cl)|(i,cl.text.split_whitespace().count().max(1)as u64)).collect::<Vec<_>>();let mut weight=order.iter().map(|(_,w)|*w).fold(0u64,u64::saturating_add);
 for(index,w)in order{if c.load(Ordering::Acquire){return Err("E_CANCELLED: visual obligation acquisition".into());}let cl=&mut clauses[index];let share=parse_budget.saturating_mul(w)/weight.max(1);weight=weight.saturating_sub(w);let b=share.max(1).min(parse_budget);if b==0{if cl.structure.is_null(){cl.structure=json!([]);}if let Some(a)=cl.structure.as_array_mut(){a.push(json!({"actualOriginalNativeScopeParseResourceDeferred":true,"actualOriginalScopeSpan":[cl.start,cl.end]}));}continue;}parse_budget-=b;
  let request=json!({"model":s.model,"text":cl.text,"language":s.language,"grant":{"work":b,"memoryBytes":grant["memoryBytes"]},"compoundComprehension":false});
  match crate::cognition::language::parse(&request,c){
   Ok(v)if v["state"]=="understood"&&v["interpretations"].as_array().is_some_and(|x|x.len()==1)=>{let reading=&v["interpretations"][0];cl.native=reading["meaning"].clone();if cl.native["unresolvedReferences"].is_null()&&reading["unresolvedReferences"].as_array().is_some_and(|x|!x.is_empty()){cl.native["unresolvedReferences"]=reading["unresolvedReferences"].clone();}cl.native["actualOriginalClauseLocalInputSpan"]=json!([cl.start,cl.end]);},
   Ok(v)=>{if cl.structure.is_null(){cl.structure=json!([]);}if let Some(a)=cl.structure.as_array_mut(){a.push(json!({"actualOriginalNativeScopeParseState":v["state"],"actualOriginalNativeScopeParseCompleteSearch":v["completeSearch"],"actualExactOriginalScopeSpan":[cl.start,cl.end],"actualOriginalScopeNativeMeaningNotInvented":true}));}},
   Err(e)if e.starts_with("E_CANCELLED:")=>return Err(e),Err(e)=>{if cl.structure.is_null(){cl.structure=json!([]);}if let Some(a)=cl.structure.as_array_mut(){a.push(json!({"actualOriginalNativeScopeParseResourceDeferred":e.starts_with("E_RESOURCE"),"actualOriginalScopeNativeMeaningNotInvented":true,"actualExactOriginalScopeSpan":[cl.start,cl.end]}));}}
  }
  admit_native_clause(cl);
 }
 for cl in &mut clauses{if required_clause(cl,&required){admit_compositional_source_meaning(s,cl,&contract);}}
 Ok(Prepared{clauses,contract})
}
/// Reuse independently acquired exact compound clause boundaries and any
/// actual native interpretations. Unknown clauses remain original scopes,
/// but their independently grounded source operation candidates can guide
/// a provisional source explanation without re-running all clause parsers.
pub(super) fn prepare_compound_recovery(s:&mut Interaction,receipt:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Prepared>,String>{
 if receipt["schema"]!="asterion.control.compound-language/1"||receipt["complete"]!=true||receipt["originalSurfacePreserved"]!=true{return Ok(None);}let Some(rows)=receipt["clauses"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};let mut clauses=Vec::new();let mut original=Vec::new();for row in rows{let(Some(a),Some(b))=(row["startByte"].as_u64().and_then(|v|usize::try_from(v).ok()),row["endByte"].as_u64().and_then(|v|usize::try_from(v).ok()))else{return Ok(None);};let Some(t)=s.text.get(a..b).filter(|x|Some(*x)==row["text"].as_str())else{return Ok(None);};let actual=row["interpretations"].as_array().filter(|v|v.len()==1).map(|v|&v[0]);let m=actual.filter(|x|row["state"]=="understood"&&row["verifiedSingleMeaning"]==true||row["state"]=="source-inferred-query"&&row["sourceInferredSingleMeaning"]==true&&x["independentlyAssessedFrame"]==true&&x["originalClauseSha256"]==asterion_store::persistence::hash(t.as_bytes())).map(|v|{let mut meaning=v["meaning"].clone();if meaning["unresolvedReferences"].is_null()&&v["unresolvedReferences"].as_array().is_some_and(|x|!x.is_empty()){meaning["unresolvedReferences"]=v["unresolvedReferences"].clone();}meaning}).unwrap_or(Value::Null);if !m.is_null()&&!matches!(m["act"].as_str(),Some("query"|"count-query"|"alternative-query"|"compare-query"|"comparison-query"|"counterfactual-query"|"scoped-quantified-query")){return Ok(None);}let prior=json!({"actualCompoundSourceRecoveryScope":true,"actualOriginalCompoundClauseSpan":[a,b],"actualOriginalCompoundClauseSha256":asterion_store::persistence::hash(t.as_bytes()),"actualOriginalCompoundClauseState":row["state"],"actualOriginalCompoundClauseCompleteSearch":row["completeSearch"],"actualPriorVerifiedNativeClauseMeaning":m,"originalUnrecognizedMeaningNotPromoted":true});original.push(prior.clone());clauses.push(Clause{start:a,end:b,text:t.into(),needs:BTreeSet::new(),native:m,qualified:BTreeMap::new(),structure:json!([prior]),negative:false,modifiers:vec![]});}
 let mut contract=acquire_structure(s,&mut clauses,grant,c)?;for cl in &mut clauses{let matching=original.iter().filter(|r|span(&r["actualOriginalCompoundClauseSpan"]).is_some_and(|p|overlaps((cl.start,cl.end),p))).cloned().collect::<Vec<_>>();if cl.structure.is_null(){cl.structure=json!([]);}if let Some(v)=cl.structure.as_array_mut(){for r in matching{if !v.contains(&r){v.push(r);}}}if cl.structure.as_array().into_iter().flatten().any(|r|r["actualNativeOriginalOperationScope"]["actualOriginalNegativeDirective"]==true&&span(&r["actualNativeOriginalOperationScope"]["originalPredicateSpan"]).is_some_and(|p|overlaps((cl.start,cl.end),p))){cl.negative=true;}admit_native_clause(cl);}
 retain_independent_source_clauses(&mut clauses,&contract);let required=required_original_scopes(s,&contract);for cl in &mut clauses{if required_clause(cl,&required){admit_compositional_source_meaning(s,cl,&contract);}}
 contract["actualPriorExactCompoundSourceClauseRecovery"]=json!({"actualOriginalCompoundReceiptSha256":asterion_store::persistence::hash(receipt.to_string().as_bytes()),"actualOriginalCompoundClauseScopes":original,"originalUnacquiredMeaningsRemainUnresolved":true,"noExternalEffectsAuthorized":true});Ok(Some(Prepared{clauses,contract}))
}
fn native_scope_span(scope:&Value)->Option<(usize,usize)>{let mut exact=span(&scope["originalPredicateSpan"])?;for p in scope["actualOriginalScope"]["sourceSpans"].as_array().into_iter().flatten().filter_map(span){exact.0=exact.0.min(p.0);exact.1=exact.1.max(p.1);}Some(exact)}
pub(super) fn recovery_operation(cl:&Clause,n:Need)->bool{cl.structure.as_array().into_iter().flatten().any(|r|r["actualNativeOperationReading"]["operationId"]==kind(n)&&native_scope_span(&r["actualNativeOriginalOperationScope"])==Some((cl.start,cl.end))&&r["actualNativeOperationReading"]["originalAcquiredRoleWitnesses"].as_array().into_iter().flatten().any(|w|w["sharedOriginalLexicalConceptIds"].as_array().is_some_and(|s|!s.is_empty())||w["conditionalTaxonomicOperationCandidateOnly"]==true&&w["actualOriginalLexicalHierarchyPath"].as_array().is_some_and(|p|!p.is_empty())))}
pub(super) fn compound_source_recovery_intent(p:&Prepared)->bool{native_review_intent(p)||p.clauses.iter().any(|cl|!cl.negative&&cl.needs.iter().any(|n|recovery_operation(cl,*n)))}
/// Non-English entry may proceed only with actual acquired native read-only
/// intent, not an English surface detector or a translated guess.
pub(super) fn native_goal_scopes(p:&Prepared,s:&Interaction)->Value{let required=required_original_scopes(s,&p.contract);let rows=p.clauses.iter().filter(|cl|required_clause(cl,&required)).map(|cl|{let tokens=p.contract["actualOriginalStructuralObligationContract"]["sourceTokens"].as_array().into_iter().flatten().filter(|t|span(&t["originalSpan"]).is_some_and(|x|overlaps((cl.start,cl.end),x))).cloned().collect::<Vec<_>>();json!({"actualOriginalObjectiveSpan":[cl.start,cl.end],"actualOriginalObjectiveClause":cl.text,"actualOriginalObjectiveClauseSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualOriginalNativeClauseMeaning":cl.native,"actualOriginalStructuralRoleTokens":tokens,"actualOriginalCompleteNativeRequestRolePlan":source_multilingual_visual_references::original_request_role_plan(s,cl,&p.contract),"actualOriginalNegativeDirective":cl.negative,"actualOriginalUnrecognizedScope":cl.native.is_null(),"actualRequiredOriginalSourceScope":true,"actualOriginalNativeScopeParseResourceDeferred":cl.structure.as_array().into_iter().flatten().any(|r|r["actualOriginalNativeScopeParseResourceDeferred"]==true),"actualNativeOperationCandidateWitnesses":cl.qualified.iter().map(|(n,v)|json!({"operationId":kind(*n),"actualOriginalNativeOperationWitnesses":v})).collect::<Vec<_>>(),"actualProvisionalOriginalSourceOperationCandidates":cl.structure.as_array().into_iter().flatten().filter(|v|v["actualNativeOperationReading"]["operationId"].is_string()).cloned().collect::<Vec<_>>()})}).collect::<Vec<_>>();json!({"schema":"asterion.control.prepared-original-native-source-goal-scopes/1","actualOriginalObjectiveSource":s.source,"actualOriginalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalSourceNativeClauseScopes":rows,"actualOriginalIndependentNativeClauseMeaningsNotMerged":true,"newCaptureOrExecutionAuthorized":false})}
/// A general question about an already selected source does not require the
/// owner to use our implemented operation vocabulary. Preserve genuine open
/// interrogative structure, with no explicit competing operation, as a
/// provisional whole-scene request. Source evidence answers the provisional
/// reading; it does not retroactively certify an unrecognized clause.
fn native_open_scene_intent(cl:&Clause,contract:&Value)->bool{
 if cl.negative||cl.qualified.keys().any(|k|!matches!(*k,Need::Overview|Need::Semantics)){return false;}
 if matches!(cl.native["act"].as_str(),Some("count-query"|"compare-query"|"comparison-query"|"counterfactual-query"|"alternative-query")){return false;}
 let tokens=contract["actualOriginalStructuralObligationContract"]["sourceTokens"].as_array().into_iter().flatten().filter(|t|span(&t["originalSpan"]).is_some_and(|p|overlaps((cl.start,cl.end),p))).collect::<Vec<_>>();
 let native_query=cl.native["act"]=="query";let question=tokens.iter().any(|t|t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("PronType=Int")||v.contains("Mood=Int")));
 let personal=tokens.iter().any(|t|matches!(t["partOfSpeech"].as_str(),Some("PRON"|"DET"))&&t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("Person=1")||v.contains("Person=2")));
 let deictic=tokens.iter().any(|t|t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("PronType=Dem")));
 // The modality words serve only as attachment anchors for this routing
 // hypothesis, never as labels or answer evidence for the original source.
 let source_words=words(&cl.text);let media=source_words.iter().any(|w|matches!(w.as_str(),"image"|"images"|"picture"|"photo"|"scene"|"visual"|"video"|"recording"|"frame"|"screen"|"diagram"|"chart"|"figure"|"source"|"here"));
 if !native_query&&!question&&!(media&&cl.text.ends_with(['?','？'])){return false;}
 let nouns=tokens.iter().filter(|t|matches!(t["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"))).count();
 let semantic_open=cl.native["atoms"].as_array().into_iter().flatten().any(|a|a["arguments"].as_array().into_iter().flatten().any(|v|crate::cognition::semantic::variable(v).is_some()));
 (media||deictic||nouns==0&&native_query&&semantic_open)&&(!personal||media||deictic)
}
/// Reuse original native read-purpose scopes for acoustic source binding
/// before a mechanism selects a domain. A temporal/deictic source role is
/// still independently required by the acoustic source reader.
pub(super) fn native_audio_read_scopes(p:&Prepared,s:&Interaction)->Vec<Value>{
 let required=required_original_scopes(s,&p.contract);
 p.clauses.iter().filter(|cl|required_clause(cl,&required)&&!cl.negative).filter_map(|cl|{
  let tokens=p.contract["actualOriginalStructuralObligationContract"]["sourceTokens"].as_array().into_iter().flatten().filter(|t|span(&t["originalSpan"]).is_some_and(|x|overlaps((cl.start,cl.end),x))).collect::<Vec<_>>();
  let query=matches!(cl.native["act"].as_str(),Some("query"|"count-query"|"alternative-query"|"compare-query"|"comparison-query"|"counterfactual-query"))||tokens.iter().any(|t|t["observedStructuralTag"].as_str().is_some_and(|v|v.contains("PronType=Int")||v.contains("Mood=Int")));
  if !query&&cl.qualified.is_empty(){return None;}
  let duration=source_visual_measurement::requests_duration(cl);
  let contextual=tokens.iter().any(|t|t["observedStructuralTag"].as_str().is_some_and(|tag|tag.contains("PronType=Dem")||tag.contains("Tense=Past"))||t["dependentRole"].as_str().is_some_and(|r|matches!(r,"amod"|"advmod"|"nmod"|"obl")));
  if !duration&&!contextual{return None;}
  Some(json!({"actualOriginalReadScopeSpan":[cl.start,cl.end],"actualOriginalReadScopeSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualDurationQuantityRequested":duration,"actualNativeReadOperationKinds":cl.qualified.keys().map(|n|kind(*n)).collect::<Vec<_>>(),"actualOriginalNativeQuestionScope":query,"actualOpenNativeQuestionNotYetSourceProof":cl.qualified.is_empty()}))
 }).collect()
}
/// Reversible analysis may investigate an actual selected source while its
/// operation-role meaning remains a competing hypothesis. The final source
/// answer still needs independently bound original evidence for each scope.
/// No action, source creation, or objective completion follows here.
pub(super) fn has_acquired_original_read_hypothesis(p:&Prepared,s:&Interaction)->bool{
 let original=&p.contract["actualOriginalStructuralObligationContract"];
 original["originalObjective"]==s.text&&original["originalSha256"]==asterion_store::persistence::hash(s.text.as_bytes())&&original["externalEffectsAuthorized"]==false&&
 (original["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten().any(|r|r["questionPunctuation"]==true)||!control_language_structure::discourse::read_only_requested_content_hypotheses(original).is_empty())
}
pub(super) fn native_review_intent(p:&Prepared)->bool{let kinds=p.clauses.iter().filter(|c|!c.negative).flat_map(|c|c.qualified.keys().copied()).collect::<BTreeSet<_>>();let native_read=p.clauses.iter().any(|c|!c.negative&&matches!(c.native["act"].as_str(),Some("query"|"count-query"|"alternative-query"|"compare-query"|"comparison-query"|"counterfactual-query")));let source_read=p.contract["actualSharedOriginalOperationGrounding"]["actualNativeOperationReadings"].as_array().into_iter().flatten().any(|r|r["uniquePredicateOperationReading"].as_str().and_then(need_for).is_some()&&r["actualOriginalDirectiveMorphology"]==true&&r["actualOriginalNegativeDirective"]!=true);native_read||source_read&&!kinds.is_empty()||p.clauses.iter().any(|cl|native_open_scene_intent(cl,&p.contract))}
/// Replaying an interrupted original observation may use the common
/// analyzer only when every required original clause has a qualified
/// source-read interpretation (or its explicit read limitation). This
/// is stronger than one specialist recognizing a visually related word.
pub(super) fn all_interrupted_original_read_scopes(p:&Prepared,s:&Interaction,c:&AtomicBool)->Result<bool,String>{
 let required=required_original_scopes(s,&p.contract);if required.is_empty(){return Ok(false);}let mut positive=false;
 for ((a,b),negative) in required{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original interrupted read scope".into());}let Some(cl)=p.clauses.iter().find(|cl|cl.start==a&&cl.end==b)else{return Ok(false);};
  if cl.structure.as_array().into_iter().flatten().any(|r|r["actualNativeOriginalInteractionPlanIntent"].is_object()){return Ok(false);}
  let query=matches!(cl.native["act"].as_str(),Some("query"|"count-query"|"alternative-query"|"compare-query"|"comparison-query"|"counterfactual-query"));let qualified=!cl.qualified.is_empty();
  let source_observer=super::super::source_elysium_av_context::current_present_scope(s,[a,b],c)?.is_some();
  if !(query||qualified||native_open_scene_intent(cl,&p.contract)||source_observer){return Ok(false);}positive|=!negative&&!cl.negative;
 }
 Ok(positive)
}
pub(super) fn foreign_review_intent(p:&Prepared)->bool{native_review_intent(p)}
pub(super) fn compose_explanation(s:&Interaction,scene:&Value,reading:&Value,grant:&Value,c:&AtomicBool)->Result<Option<(String,Value)>,String>{source_visual_discourse_program::compose(s,scene,reading,grant,c)}
pub(super) fn obligation_outcome_ledger(s:&Interaction,scene:&Value,reading:&Value,grant:&Value,c:&AtomicBool)->Result<Value,String>{source_visual_obligation_outcomes::build(s,scene,reading,grant,c)}
pub(super) fn delivered_source_experience(s:&Interaction,scene:&Value,reading:&Value,recovery:bool,surfaced:bool)->(Option<bool>,Value){source_visual_obligation_outcomes::delivered_experience(s,scene,reading,recovery,surfaced)}

pub(super) fn has_live_explanation_context(s:&Interaction)->bool{source_visual_explanatory_context::available(s)||source_quantity_network_context::available(s)}
pub(super) fn has_live_quantity_context(s:&Interaction)->bool{source_quantity_network_context::available(s)}
/// Independent local replay of a directed pixel network. Canonical source
/// dependency presence is required for every original relation and frame;
/// the more general language interpretation may still be unresolved.
pub(super) fn verify_local_pixel_network(s:&Interaction,scene:&Value,reading:&mut Value,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let canonical=&scene["actualCanonicalMeaningGraphProof"];
 if canonical["schema"]!="asterion.control.native-unified-scene-meaning-proof/1"{return Ok(());}
 let live=s.evidence.roots().collect::<BTreeSet<_>>();
 let roots=scene["actualSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 if roots.is_empty()||roots.iter().any(|r|!live.contains(r)){return Ok(());}
 let relations=edges(scene);
 let Some(rows)=reading["actualIndependentSourceObligationAnswers"].as_array_mut()else{return Ok(());};
 let mut local_grant=grant.clone();let count=rows.iter().filter(|r|r["actualAcquiredObligationKind"]=="directed-source-connection"&&r["actualOriginalSourceWitnesses"].as_array().is_some_and(|v|v.iter().any(|w|w["actualOriginalSourceDirectedRouteInventory"].is_array()))).count();
 if count==0{return Ok(());}local_grant["work"]=json!(grant["work"].as_u64().unwrap_or(10000).checked_div(count as u64).unwrap_or(0));
 let mut cached=BTreeMap::<String,Option<(String,Vec<Value>)>>::new();
 for (i,row) in rows.iter_mut().enumerate(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: local original pixel route replay".into());}
  if row["actualAcquiredObligationKind"]!="directed-source-connection"{continue;}
  let Some(witnesses)=row["actualOriginalSourceWitnesses"].as_array().filter(|v|v.iter().any(|w|w["actualOriginalSourceDirectedRouteInventory"].is_array()))else{continue;};
  let Some((a,z))=span(&row["actualOriginalObjectiveSpan"])else{continue;};let Some(raw)=s.text.get(a..z)else{continue;};
  if row["actualOriginalObjectiveClause"]!=raw||row["actualOriginalObjectiveClauseSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){continue;}
  let proofs=canonical["actualOriginalObligationProofs"].as_array().into_iter().flatten().filter(|p|p["actualOriginalSourceObligationRowOrdinal"]==json!(i)&&p["actualExactOriginalSourceObligationRowIdentity"]==row["actualExactOriginalSourceObligationRowIdentity"]&&p["actualOriginalObjectiveSpan"]==row["actualOriginalObjectiveSpan"]).collect::<Vec<_>>();
  let [proof]=proofs.as_slice()else{continue;};
  if proof["unresolvedOriginalOccurrenceIds"].as_array().is_none_or(|v|!v.is_empty())||proof["unresolvedOriginalRelationIds"].as_array().is_none_or(|v|!v.is_empty())||proof["actualCanonicalObligationReadingProof"]["actualIndependentSourceRuleContraryEvidence"]==true{continue;}
  let ids=row["actualSelectedSourceRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  if ids.iter().any(|id|!canonical["actualSelectedSourceRelationProofs"].as_array().into_iter().flatten().any(|p|p["actualOriginalSceneRelationId"]==*id&&p["actualTypedSourceProof"]["actualSourceCompositionClosureComplete"]==true&&p["actualTypedSourceProof"]["actualIndependentSourceRuleContraryEvidence"]!=true)){continue;}
  let key=if let Some((start,end))=original_route_operands(raw){json!(["directed-route",start,end]).to_string()}else{raw.to_owned()};
  let current=if let Some(previous)=cached.get(&key){previous.clone()}else{let found=source_network_answer(scene,&relations,raw,&s.text,&local_grant,c)?;cached.insert(key,found.clone());found};
  let Some((surface,reopened))=current else{continue;};
  if &reopened!=witnesses||surface.trim().is_empty(){continue;}
  let digest=asterion_store::persistence::hash(&serde_json::to_vec(witnesses).map_err(|e|e.to_string())?);
  let body=json!({"schema":"asterion.control.exact-local-source-constraint-replay/1","actualOriginalObjectiveSource":s.source,"actualOriginalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalScope":[a,z],"actualOriginalClauseSha256":asterion_store::persistence::hash(raw.as_bytes()),"actualVerifiedLocalSourceWitnessSetDigest":digest,"actualVerifiedSourceRoots":roots,"actualExactSourceConstraintSurface":surface,"actualExactSourceConstraintSurfaceSha256":asterion_store::persistence::hash(surface.as_bytes()),"actualIndependentReplayedGraphOrQuantityConsequence":true,"actualIndependentPixelNetworkReplay":true,"actualCanonicalSourceProofDigest":canonical["actualCanonicalMeaningGraphDigest"],"actualWholeClauseOrObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false});
  let pin=asterion_store::persistence::hash(&serde_json::to_vec(&body).map_err(|e|e.to_string())?);
  row["actualVerifiedLocalSourceConstraintSurface"]=json!({"body":body,"digest":pin});
 }
 Ok(())
}

pub(super) fn verify_local_quantity_consequences(s:&Interaction,scene:&Value,reading:&mut Value,grant:&Value,c:&AtomicBool)->Result<(),String>{source_quantity_network_context::verify_local_consequences(s,scene,reading,grant,c)}
pub(super) fn remember_explanation_context(s:&mut Interaction,scene:&Value,answer:&Value){source_visual_explanatory_context::remember(s,scene,answer);source_visual_reference_continuation::remember(s,scene,answer);source_visual_relational_comparison::remember(s,scene,answer)}
/// Reuse the common scene discourse on a compact, exact endpoint-local
/// projection. Whole historical scene explanations remain available to
/// separately requested earlier/temporal clauses, not the current observer
/// obligation. Only original evidence and corroborated local relations are
/// projected; no whole-world inference is invented or marked complete.
fn current_endpoint_scene(scene:&Value,scope:&Value,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let ids=source_visual_query_binding::endpoint_occurrences(scene,scope);if ids.is_empty(){return Ok(None);}
 let mut roots=scope["actualExactBoundProjectionSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if let Some(root)=scope["actualReviewedEndpointPairRoot"].as_str(){roots.insert(root.into());}
 let local_facts=|row:&Value|row["sourceFacts"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|f|f["sourceRoot"].as_str().is_some_and(|p|roots.contains(p))));
 let local_dependency=|v:&Value|{let mut stack=vec![v];while let Some(x)=stack.pop(){match x{Value::String(id) if scene["occurrences"].get(id.as_str()).is_some()&&!ids.contains(id)=>return false,Value::Array(a)=>stack.extend(a),Value::Object(o)=>stack.extend(o.values()),_=>{}}}true};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8;let mut spent=0u64;let mut charge=|x:&Value|->Result<bool,String>{let n=crate::cognition::engineering::resident_bytes(x)?.saturating_mul(2);if spent.saturating_add(n)>memory{return Ok(false);}spent=spent.saturating_add(n);Ok(true)};
 let mut occurrences=serde_json::Map::new();let mut relations=serde_json::Map::new();let mut concepts=Vec::new();let mut deferred=0usize;
 for id in &ids{if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original endpoint scene projection".into());}let o=&scene["occurrences"][id];if !local_facts(o){deferred+=1;continue;}if !charge(o)?{deferred+=1;continue;}let mut o=o.clone();if let Some(cues)=o["sourceCues"].as_array_mut(){cues.retain(|v|local_facts(v)&&v["authority"]!="native-source-earlier-preview-ocr-hypothesis");}if let Some(attrs)=o["sourceAttributes"].as_array_mut(){attrs.retain(|v|local_dependency(v));}occurrences.insert(id.clone(),o);}
 if occurrences.is_empty(){return Ok(None);}
 for(id,r)in scene["relations"].as_object().into_iter().flatten(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original endpoint relation projection".into());}if !r["from"].as_str().is_some_and(|id|occurrences.contains_key(id))||!r["to"].as_str().is_some_and(|id|occurrences.contains_key(id))||!local_facts(r)||!local_dependency(r){continue;}if !charge(r)?{deferred+=1;continue;}relations.insert(id.clone(),r.clone());}
 for row in scene["conceptCandidates"].as_array().into_iter().flatten(){if !row["occurrence"].as_str().is_some_and(|id|occurrences.contains_key(id))||row["authority"]=="native-source-earlier-preview-ocr-hypothesis"||!local_facts(row)||!local_dependency(row){continue;}if !charge(row)?{deferred+=1;continue;}concepts.push(row.clone());}
 Ok(Some(json!({"schema":"asterion.control.native-unified-perceptual-scene/1","candidateProjectionOnly":false,"actualSourceRoots":roots,"occurrences":occurrences,"relations":relations,"conceptCandidates":concepts,"actualOriginalSourceSceneResourceProjectionIncomplete":deferred>0,"actualDeferredCurrentEndpointProjectionCount":deferred,"actualCurrentEndpointProjectionForOriginalClauseOnly":true,"actualOriginalCurrentEndpointObservationScope":scope})))
}
pub(super) fn answer(s:&mut Interaction,scene:&Value,grant:&Value,c:&AtomicBool,prepared:Option<Prepared>)->Result<Option<(Value,String)>,String>{
 if scene["schema"]!="asterion.control.native-unified-perceptual-scene/1"{return Ok(None);}let Prepared{mut clauses,contract}=match prepared{Some(p)=>p,None=>prepare(s,grant,c)?};retain_independent_source_clauses(&mut clauses,&contract);admit_required_original_scopes(s,&mut clauses,&contract);let required=required_original_scopes(s,&contract);clauses.retain(|cl|required_clause(cl,&required));let audio_only=scene["actualQualifiedOriginalAudioSourceBinding"]["schema"]=="asterion.control.native-original-audio-read-scope/2"&&!scene["occurrences"].as_object().into_iter().flatten().any(|(_,o)|matches!(o["scope"]["kind"].as_str(),Some("raster"|"artifact")));if !audio_only{source_interaction_evidence_plan::prepare_intent(s,scene,&mut clauses,&contract,grant,c)?;source_multilingual_visual_references::acquire(s,scene,&mut clauses,&contract,grant,c)?;}let outcome_scopes=native_goal_scopes(&Prepared{clauses:clauses.clone(),contract:contract.clone()},s);let kinds=clauses.iter().flat_map(|x|x.needs.iter().copied()).collect::<BTreeSet<_>>();let mut semantic_answers=Vec::new();let mut counterfactuals=Vec::new();let mut scene_explanations=Vec::new();let mut episode_explanations=Vec::new();let mut independent_comparisons=Vec::new();let mut explanations=Vec::new();let mut exact_query_scopes=BTreeSet::<(usize,usize)>::new();
 // One original-clause agenda. Evaluate the acquired native query binding
 // first, then only independently relevant complementary evidence for
 // that request. A successful narrow atom never consumes other original
 // clauses; already covered conjunctive query scopes are not reinterpreted
 // by every source observer.
 let scope_count=clauses.iter().filter(|cl|!cl.negative).count().max(1)as u64;
 let mut scope_grant=grant.clone();scope_grant["work"]=json!(grant["work"].as_u64().unwrap_or(10000)/scope_count);
 let roots=scene["actualSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let temporal=scene["occurrences"].as_object().into_iter().flatten().any(|(_,o)|o["scope"]["kind"]=="clock");
 let live_preview=roots.iter().any(|r|r.starts_with("reviewed-preview:")||r.starts_with("reviewed-screen-tracker:"));
 let live_revision=scene["actualOriginalSourceSemanticRevisionContinuity"]["schema"]=="asterion.control.native-original-source-semantic-context/1";
 let mut current_scope_answers=BTreeSet::<(usize,usize)>::new();let mut acoustic_scope_answers=BTreeSet::<(usize,usize)>::new();let mut acoustic_temporal_scope_answers=BTreeSet::<(usize,usize)>::new();
 for cl in &clauses{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original native source obligation execution".into());}if cl.negative{continue;}
  let act=cl.native["act"].as_str().unwrap_or("");let native_query=matches!(act,"query"|"count-query"|"alternative-query");let compare=matches!(act,"compare-query"|"comparison-query")||cl.qualified.contains_key(&Need::Compare);let wants_explanation=cl.native["explain"]==true||[Need::Overview,Need::Semantics,Need::Consequence].iter().any(|n|cl.qualified.contains_key(n)||recovery_operation(cl,*n));
  let scope_work=scope_grant["work"].as_u64().unwrap_or(0);if scope_work==0{continue;}let mut query_grant=scope_grant.clone();query_grant["work"]=json!(if native_query{scope_work.saturating_mul(2)/3}else{scope_work/3});
  // A temporally scoped original acoustic constituent is not an ordinary
  // image label. Use its independent accepted frame/clock evidence first;
  // never let unrelated whole-scene fallback stand in for this relation.
  if let Some(row)=source_visual_episode_discourse::acoustic_constituent_temporal_answer(s,scene,cl,&contract,&scope_grant,c)?{
   episode_explanations.push(row);if source_visual_episode_discourse::acoustic_constituent_temporal_exclusive(cl){acoustic_temporal_scope_answers.insert((cl.start,cl.end));continue;}
  }
  let mut exact_query=false;let mut continuation_attempted=false;
  if query_grant["work"].as_u64().unwrap_or(0)>0&&(native_query||act.is_empty()||has_live_explanation_context(s)){
   let candidates=source_visual_reference_continuation::candidates(s,scene,cl,&contract,&query_grant,c)?;continuation_attempted=!candidates.is_empty();
   let mut local=query_grant.clone();local["work"]=json!(query_grant["work"].as_u64().unwrap_or(0)/(candidates.len().max(1)as u64));
   for candidate in candidates{let meaning=&candidate["actualConditionalNativeFollowupMeaning"];let ambiguous=candidate["actualCompetingReferenceScopeRetained"]==true;if meaning.is_null(){semantic_answers.push((json!({"schema":"asterion.control.native-source-visual-reference-continuation-unresolved/1","actualOriginalObjectiveSpan":[cl.start,cl.end],"actualOriginalObjectiveClause":cl.text,"actualOriginalObjectiveClauseSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualOriginalSourceContinuationEvidence":candidate["actualOriginalSourceContinuationEvidence"],"actualSourceObligationState":"unresolved-reference-alternatives","actualSourceBindingProofAlternatives":[],"physicalWorldTruthEstablished":false}),"The original visual follow-up reference remains unresolved; I have not substituted an arbitrary source object.".into()));continue;}
    if let Some((mut r,mut t))=source_visual_query_binding::answer(s,scene,meaning,[cl.start,cl.end],&cl.structure,&local,c)?{
     exact_query|=!ambiguous&&r["actualSourceObligationState"]=="conditional-source-joint-binding"&&r["actualSourceBindingSearchComplete"]==true&&r["actualOriginalSourceConstantMentionIdentityComplete"]!=false&&r["actualSourceBindingProofAlternatives"].as_array().is_some_and(|p|!p.is_empty()&&p.iter().all(|w|w["actualOpposingSourceRelationWitnesses"].as_array().is_none_or(Vec::is_empty)))&&if act=="count-query"{r["actualNativeSourceCountProof"]["actualSourceCountSearchCompleteForAdmittedWorlds"]==true&&r["actualNativeSourceCountProof"]["actualProjectionComparisonCompleteForAllMatchingBindings"]==true}else{true};
     r["actualOriginalNativeReferenceContinuation"]=candidate;if ambiguous{r["actualSourceObligationState"]=json!("conditional-source-reference-interpretation-alternative");t.push_str(" This is one competing interpretation of the original follow-up reference, not a selected referent.");}semantic_answers.push((r,t));
    }
   }
  }
  if exact_query{exact_query_scopes.insert((cl.start,cl.end));}
  if let Some(scope)=super::source_elysium_av_context::current_present_scope(s,[cl.start,cl.end],c)?{
   // This clause's source was acquired from a specific already accepted
   // endpoint. Keep all other clauses in the ordinary agenda, but do not
   // let whole-history fallback supply facts about this current observation.
   current_scope_answers.insert((cl.start,cl.end));
   if !exact_query||wants_explanation||compare{
    let mut scoped=scope_grant.clone();scoped["work"]=json!(if continuation_attempted{scope_work.saturating_sub(query_grant["work"].as_u64().unwrap_or(0))}else{scope_work});
    let current=current_endpoint_scene(scene,&scope,&scoped,c)?;
    if let Some(current)=current.as_ref(){
     let mut delivered=false;
     if let Some((mut row,mut text))=source_visual_scene_discourse::answer(s,current,cl,&contract,&scoped,c)?{
      row["actualCurrentPresentPerceptionObserverScope"]=scope.clone();row["actualCurrentEndpointProjectionDeferredCount"]=current["actualDeferredCurrentEndpointProjectionCount"].clone();if current["actualOriginalSourceSceneResourceProjectionIncomplete"]==true{row["actualSourceObligationState"]=json!("resource-deferred-endpoint-context");text.push_str(" Additional endpoint evidence remains resource-deferred.");}text.push_str(" This uses the reviewed current endpoint only, not earlier retained frames.");scene_explanations.push((row,text));delivered=true;
     }
     let labels=source_labels(current);let regions=regions(current);let groups=make_groups(&regions,&labels,c)?;let edges=edges(current);
     for n in cl.qualified.keys().copied().chain(cl.needs.iter().copied().filter(|n|recovery_operation(cl,*n))).collect::<BTreeSet<_>>(){if exact_query&&!matches!(n,Need::Overview|Need::Semantics|Need::Consequence)||delivered&&matches!(n,Need::Overview|Need::Semantics){continue;}let mut row=answer_section(n,cl,current,&groups,&labels,&regions,&edges,&s.text,&scoped,c)?;row["actualCurrentPresentPerceptionObserverScope"]=scope.clone();row["actualCurrentEndpointProjectionDeferredCount"]=current["actualDeferredCurrentEndpointProjectionCount"].clone();if current["actualOriginalSourceSceneResourceProjectionIncomplete"]==true{row["actualSourceObligationState"]=json!("resource-deferred-endpoint-context");}let text=row["answerText"].as_str().unwrap_or("Current endpoint obligation unresolved.").to_owned();scene_explanations.push((row,text));delivered=true;}
     if delivered{continue;}
    }
    if !exact_query{semantic_answers.push((json!({"actualOriginalObjectiveSpan":[cl.start,cl.end],"actualOriginalObjectiveClause":cl.text,"actualOriginalObjectiveClauseSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualOriginalNativeClauseMeaning":cl.native,"actualCurrentPresentPerceptionObserverScope":scope,"actualSourceObligationState":"unresolved","actualEvidenceQualification":"unresolved-current-endpoint-meaning","actualSourceBindingProofAlternatives":[],"physicalWorldTruthEstablished":false}),"The accepted current observation does not yet support the complete requested interpretation. Earlier screen evidence was not substituted.".into()));}
   }
   continue;
  }
  if act=="counterfactual-query"{let mut hypothetical_grant=scope_grant.clone();let network=source_visual_explanatory_context::network_consequence_available(scene,cl);if network{hypothetical_grant["work"]=json!(scope_grant["work"].as_u64().unwrap_or(0)/2);}if let Some(row)=source_visual_counterfactual::answer(s,scene,cl,&contract,&hypothetical_grant,c)?{counterfactuals.push(row);}if network{if let Some(row)=source_visual_explanatory_context::network_consequence_answer(s,scene,cl,&contract,&hypothetical_grant,c)?{explanations.push(row);}}continue;}
  // Distinct acquired explanation/comparison/screen-transition obligations
  // can supplement a complete native binding. Otherwise retain the actual
  // binding rather than spend every source observer on the same question.
  let mut acoustic_allocation=0u64;
  if source_acoustic_episode_discourse::requested(scene,cl){
   let mut local=scope_grant.clone();let left=if continuation_attempted{scope_work.saturating_sub(query_grant["work"].as_u64().unwrap_or(0))}else{scope_work};let exclusive=source_acoustic_episode_discourse::exclusive_audio_scope(scene,cl);acoustic_allocation=if exclusive{left}else{left/2};local["work"]=json!(acoustic_allocation);
   if let Some(row)=source_acoustic_episode_discourse::answer(scene,cl,&local,c)?{episode_explanations.push(row);if exclusive{acoustic_scope_answers.insert((cl.start,cl.end));continue;}}
  }
  let functional_needed=source_visual_explanatory_context::functional_available(scene,cl);let network_consequence_needed=source_visual_explanatory_context::network_consequence_available(scene,cl);if exact_query&&!wants_explanation&&!compare&&!functional_needed&&!network_consequence_needed{continue;}
  let open_scene=native_open_scene_intent(cl,&contract)||wants_explanation;
  let scene_needed=open_scene||!exact_query&&native_query;
  let episode_needed=source_visual_episode_discourse::episode_available(scene,cl)||temporal&&(open_scene||!exact_query&&native_query);
  let continuity_needed=live_revision&&(compare||wants_explanation||!exact_query&&native_query);
  let panel_compare=compare;
  let interface_needed=live_preview&&(compare||wants_explanation||!exact_query&&native_query);
  let action_plan=cl.structure.as_array().into_iter().flatten().any(|r|r["actualNativeOriginalInteractionPlanIntent"].is_object());
  let cross_needed=roots.len()>1&&(compare||wants_explanation||!exact_query&&native_query);
  let contextual_needed=wants_explanation||!exact_query&&(continuation_attempted||has_live_explanation_context(s));
  let tasks=usize::from(scene_needed)+usize::from(episode_needed)+usize::from(continuity_needed)+2*usize::from(panel_compare)+usize::from(interface_needed)+usize::from(action_plan)+usize::from(cross_needed)+usize::from(contextual_needed)+usize::from(functional_needed)+usize::from(network_consequence_needed);
  if tasks==0{continue;}
  let mut local=scope_grant.clone();let left=(if continuation_attempted{scope_work.saturating_sub(query_grant["work"].as_u64().unwrap_or(0))}else{scope_work}).saturating_sub(acoustic_allocation);local["work"]=json!(left/(tasks as u64));
  if scene_needed{if let Some(row)=source_visual_scene_discourse::answer(s,scene,cl,&contract,&local,c)?{scene_explanations.push(row);}}
  if episode_needed{if let Some(row)=source_visual_episode_discourse::answer(s,scene,cl,&contract,&local,c)?{episode_explanations.push(row);}}
  if continuity_needed{if let Some(row)=source_visual_semantic_continuity::answer(s,scene,cl,&contract,&local,c)?{independent_comparisons.push(row);}}
  if panel_compare{if let Some(row)=source_visual_relational_comparison::answer(s,scene,cl,&contract,&local,c)?{independent_comparisons.push(row);}if let Some(row)=source_visual_relational_comparison::answer_panels(s,scene,cl,&contract,&local,c)?{independent_comparisons.push(row);}}
  if interface_needed{if let Some(row)=source_live_interface_reasoning::answer(s,scene,cl,&contract,&local,c)?{independent_comparisons.push(row);}}
  if action_plan{if let Some(row)=source_interaction_evidence_plan::answer(s,scene,cl,&local,c)?{independent_comparisons.push(row);}}
  if cross_needed{if let Some(row)=source_visual_cross_source_explanation::answer(s,scene,cl,&contract,&local,c)?{independent_comparisons.push(row);}}
  if contextual_needed{if let Some(row)=source_visual_explanatory_context::answer(s,scene,cl,&contract,&local,c)?{explanations.push(row);}}
  if functional_needed{if let Some(row)=source_visual_explanatory_context::functional_answer(s,scene,cl,&local,c)?{explanations.push(row);}}
  if network_consequence_needed{if let Some(row)=source_visual_explanatory_context::network_consequence_answer(s,scene,cl,&contract,&local,c)?{explanations.push(row);}}
 }
 let semantic_resolved=semantic_answers.iter().any(|(r,_)|matches!(r["actualSourceObligationState"].as_str(),Some("conditional-source-joint-binding"|"conditional-source-reference-interpretation-alternative"|"unresolved-reference-alternatives")))||!explanations.is_empty()||!counterfactuals.is_empty()||!independent_comparisons.is_empty()||!episode_explanations.is_empty()||!scene_explanations.is_empty();
 let exact_source_request=!current_scope_answers.is_empty()||!acoustic_scope_answers.is_empty()||clauses.iter().any(|cl|!cl.negative&&(!cl.native.is_null()||!cl.qualified.is_empty()||native_open_scene_intent(cl,&contract)));
 if !exact_source_request&&!semantic_resolved&&!clauses.iter().any(|cl|cl.qualified.contains_key(&Need::Measure)||cl.needs.iter().any(|n|recovery_operation(cl,*n)))&&(kinds.len()<2||!kinds.iter().any(|n|matches!(n,Need::Hierarchy|Need::Outside|Need::Compare|Need::Count|Need::Direction|Need::Consequence))){return Ok(None);}
 let no_generic_operations=clauses.iter().all(|cl|cl.needs.iter().all(|n|exact_query_scopes.contains(&(cl.start,cl.end))&&!matches!(n,Need::Overview|Need::Semantics|Need::Consequence)||matches!(n,Need::Overview|Need::Semantics)&&scene_explanations.iter().any(|(r,_)|span(&r["actualOriginalObjectiveSpan"])==Some((cl.start,cl.end)))));let compact_only=no_generic_operations||!scene_explanations.is_empty()&&kinds.iter().all(|n|matches!(*n,Need::Overview|Need::Semantics)&&clauses.iter().filter(|cl|cl.qualified.contains_key(n)||recovery_operation(cl,*n)).all(|cl|scene_explanations.iter().any(|(r,_)|r["actualEvidenceQualification"]=="compact-original-source-semantic-claim-projection"&&span(&r["actualOriginalObjectiveSpan"])==Some((cl.start,cl.end)))));
 let labels=if compact_only{vec![]}else{source_labels(scene)};let regions=if compact_only{vec![]}else{regions(scene)};if !exact_source_request&&!semantic_resolved&&!clauses.iter().any(|cl|cl.qualified.contains_key(&Need::Measure)||cl.needs.iter().any(|n|recovery_operation(cl,*n)))&&(labels.is_empty()||regions.is_empty()){return Ok(None);}let groups=if compact_only{vec![]}else{make_groups(&regions,&labels,c)?};let edges=if compact_only{vec![]}else{edges(scene)};let mut answers=Vec::new();let mut text=String::new();for(mut r,t)in scene_explanations{r["answerText"]=json!(t);text.push_str(&format!("\nWhole source scene explanation\n{}\n",t));answers.push(r);}for(mut r,t)in episode_explanations{r["answerText"]=json!(t);text.push_str(&format!("\nOriginal source episode explanation\n{}\n",t));answers.push(r);}for(mut r,t)in independent_comparisons{r["answerText"]=json!(t);text.push_str(&format!("\nIndependent source comparison\n{}\n",t));answers.push(r);}for(mut r,t)in counterfactuals{let mut occ=BTreeSet::new();let mut rels=BTreeSet::new();witness_ids(&r,&mut occ,&mut rels);r["actualAcquiredObligationKind"]=json!("source-native-counterfactual");r["actualIntentAdmissionQualification"]=json!("actual-native-explicit-hypothetical");r["actualEvidenceQualification"]=json!("conditional-source-world-comparison");r["actualSelectedSourceOccurrenceIds"]=json!(occ);r["actualSelectedSourceRelationIds"]=json!(rels);r["actualOriginalSourceWitnesses"]=r["actualConditionalSourceWorldComparisons"].clone();r["answerText"]=json!(t);text.push_str(&format!("\nConditional source-world counterfactual\n{}\n",t));answers.push(r);}for(mut r,t)in explanations{r["actualAcquiredObligationKind"]=json!("source-contextual-explanation");r["actualIntentAdmissionQualification"]=json!("actual-native-source-role-continuity");r["actualEvidenceQualification"]=json!("source-relation-plus-conditional-native-proof");r["actualOriginalSourceWitnesses"]=json!([r["actualOriginalDirectSourceRelationshipEvidence"],r["actualConditionalNativeExplanatoryProofs"],r["actualConditionalIndependentSourceExplanationAlternatives"]]);r["answerText"]=json!(t);text.push_str(&format!("\nSource-grounded explanation\n{}\n",t));answers.push(r);}for(r,t)in semantic_answers{let mut occ=BTreeSet::new();let mut rels=BTreeSet::new();witness_ids(&r,&mut occ,&mut rels);source_visual_obligation_outcomes::binding_identity_selection(scene,&r,&mut occ,&mut rels);occ.retain(|id|valid(&scene["occurrences"][id]));rels.retain(|id|scene["relations"][id].is_object());let mut row=r;row["actualAcquiredObligationKind"]=json!("native-conjunctive-source-query");row["actualIntentAdmissionQualification"]=json!("actual-native-semantic-clause-reading");row["actualEvidenceQualification"]=json!("conditional-source-variable-binding");row["actualSelectedSourceOccurrenceIds"]=json!(occ);row["actualSelectedSourceRelationIds"]=json!(rels);row["actualOriginalSourceWitnesses"]=row["actualSourceBindingProofAlternatives"].clone();row["answerText"]=json!(t);text.push_str(&format!("\nNative source relation answer\n{}\n",t));answers.push(row);}
 // Every independently grounded exact scope is retained. A provisional
 // lexical operation candidate is not an answer-selected interpretation.
 // Native semantic clauses may be broader than a lexical role span; when
 // the broad meaning actually entails the same operation retain it as
 // separate evidence, without repeating a narrower duplicate.
 for n in kinds{let exact=clauses.iter().filter(|x|x.qualified.contains_key(&n)||recovery_operation(x,n)).collect::<Vec<_>>();let mut seen=BTreeSet::new();for cl in exact{if !seen.insert((cl.start,cl.end)){continue;}if current_scope_answers.contains(&(cl.start,cl.end))||acoustic_temporal_scope_answers.contains(&(cl.start,cl.end)){continue;}if acoustic_scope_answers.contains(&(cl.start,cl.end))&&!(n==Need::Measure&&source_visual_measurement::requests_duration(cl)){continue;}if n==Need::Consequence&&answers.iter().any(|r|r["schema"]=="asterion.control.original-source-directed-network-consequence/1"&&span(&r["actualOriginalObjectiveSpan"])==Some((cl.start,cl.end))){continue;}if exact_query_scopes.contains(&(cl.start,cl.end))&&!matches!(n,Need::Overview|Need::Semantics|Need::Consequence){continue;}if matches!(n,Need::Overview|Need::Semantics)&&answers.iter().any(|r|r["actualEvidenceQualification"]=="compact-original-source-semantic-claim-projection"&&span(&r["actualOriginalObjectiveSpan"])==Some((cl.start,cl.end))){continue;}let row=if scope_grant["work"].as_u64().unwrap_or(0)==0{section(n,cl,"Original scope proof work is resource-deferred; no source conclusion was substituted.".into(),json!([]),"unresolved")}else{answer_section(n,cl,scene,&groups,&labels,&regions,&edges,&s.text,&scope_grant,c)?};let title=match n{Need::Hierarchy=>"Nested organization",Need::Outside=>"Outside the boundary",Need::Compare=>"Group comparison",Need::Count=>"Depicted counts",Need::Direction=>"Visible connections",Need::Consequence=>"Structural consequence",Need::Semantics=>"Limits of the source",Need::Overview=>"Source overview",Need::Measure=>"Source measurements"};text.push_str(&format!("\n{title}\n{}\n",row["answerText"].as_str().unwrap_or("Unresolved source evidence.")));answers.push(row);}}
 for cl in &clauses{let covered=|p:(usize,usize)|answers.iter().any(|r|span(&r["actualOriginalObjectiveSpan"]).is_some_and(|q|q.0<=p.0&&q.1>=p.1));let tokens=contract["actualOriginalStructuralObligationContract"]["sourceTokens"].as_array().into_iter().flatten().filter_map(|t|{let p=span(&t["originalSpan"])?;if !overlaps(p,(cl.start,cl.end))||matches!(t["partOfSpeech"].as_str(),Some("PUNCT"|"CCONJ"|"SCONJ")){return None;}Some(p)}).collect::<Vec<_>>();if !covered((cl.start,cl.end))&&(tokens.is_empty()||tokens.iter().any(|p|!covered(*p))){answers.push(json!({"actualOriginalObjectiveSpan":[cl.start,cl.end],"actualOriginalObjectiveClause":cl.text,"actualOriginalObjectiveClauseSha256":asterion_store::persistence::hash(cl.text.as_bytes()),"actualOriginalClauseStructuralEvidence":cl.structure,"actualNativeClauseMeaning":cl.native,"actualIntentAdmissionQualification":"unresolved-original-request-scope","actualSourceObligationState":"unresolved","actualEvidenceQualification":"unresolved","answerText":"This original request scope has not been independently interpreted.","actualSelectedSourceOccurrenceIds":[],"actualSelectedSourceRelationIds":[]}));}}for prior in contract["actualPriorExactCompoundSourceClauseRecovery"]["actualOriginalCompoundClauseScopes"].as_array().into_iter().flatten(){if !prior["actualPriorVerifiedNativeClauseMeaning"].is_null(){continue;}let Some(p)=span(&prior["actualOriginalCompoundClauseSpan"])else{continue;};if reconciled_dependent_original_scope(&contract,p){continue;}let Some(raw)=s.text.get(p.0..p.1)else{continue;};answers.push(json!({"actualOriginalObjectiveSpan":[p.0,p.1],"actualOriginalObjectiveClause":raw,"actualOriginalObjectiveClauseSha256":prior["actualOriginalCompoundClauseSha256"],"actualAcquiredObligationKind":"original-compound-native-meaning-unresolved","actualIntentAdmissionQualification":"original-native-compound-clause-remains-unrecognized","actualSourceObligationState":"unresolved","actualEvidenceQualification":"unresolved","actualPriorOriginalCompoundClauseScope":prior,"answerText":"The original native clause reading is still unresolved; any nearby source interpretation is provisional, not a fully understood instruction.","actualSelectedSourceOccurrenceIds":[],"actualSelectedSourceRelationIds":[]}));}let native=&contract["actualSharedOriginalOperationGrounding"];for scope in native["actualUnresolvedOriginalClauseScopes"].as_array().into_iter().flatten().chain(native["actualNativeOperationReadings"].as_array().into_iter().flatten().filter(|r|r["actualUnresolvedOperationScope"]==true)){let Some(ps)=span(&scope["originalPredicateSpan"])else{continue;};let Some(raw)=s.text.get(ps.0..ps.1)else{continue;};if answers.iter().any(|r|r["actualIntentAdmissionQualification"]=="source-structural-lexical-operation-candidate"&&span(&r["actualOriginalObjectiveSpan"]).is_some_and(|p|p.0<=ps.0&&p.1>=ps.1)){continue;}answers.push(json!({"actualOriginalObjectiveSpan":[ps.0,ps.1],"actualOriginalObjectiveClause":raw,"actualOriginalObjectiveClauseSha256":asterion_store::persistence::hash(raw.as_bytes()),"actualOriginalNativeUnresolvedOperationScope":scope,"actualIntentAdmissionQualification":"unresolved-native-original-operation-scope","actualSourceObligationState":"unresolved","actualEvidenceQualification":"unresolved","answerText":"This original native operation scope remains unresolved or resource-deferred.","actualSelectedSourceOccurrenceIds":[],"actualSelectedSourceRelationIds":[]}));}let extra_source_constraints=source_quantity_network_context::collect(s,scene,&clauses,&contract,grant,c)?;for row in extra_source_constraints{if let Some(surface)=row["answerText"].as_str(){text.push_str("\n");text.push_str(surface);}answers.push(row);}let mut reference_grant=grant.clone();reference_grant["work"]=json!(grant["work"].as_u64().unwrap_or(4096)/4);let mut reference=super::source_document_attributed_scope::ContextIndex::new(s,scene,&reference_grant,c)?;for row in &mut answers{if let Some((proof,explanation))=reference.quantitative(row,&s.language,c)?{row["actualOriginalDocumentVisualQuantitativeConsequence"]=proof;let prior=row["answerText"].as_str().unwrap_or("");row["answerText"]=json!(format!("{prior}\n{explanation}"));text.push_str("\n");text.push_str(&explanation);}if let Some(original)=row["actualOriginalObjectiveClause"].as_str(){if let Some((witness,explanation))=reference.explain(original,&row["actualOriginalObjectiveSpan"],&s.language){row["actualAttributedReferenceSourceContext"]=witness;let prior=row["answerText"].as_str().unwrap_or("");row["answerText"]=json!(format!("{prior}\n{explanation}"));text.push_str("\n");text.push_str(&explanation);}}}if reference.consumed()>0{super::experience(s,"language.source-scoped-reference-meaning",reference.consumed(),Some(reference.explained()>0),Value::Null);}let accepted=answers.iter().filter(|x|matches!(x["actualSourceObligationState"].as_str(),Some("source-qualified"|"conditional-source-joint-binding"|"conditional-source-contextual-explanation"|"conditional-source-counterfactual"))).count();let visible=answers.iter().any(|x|x["actualOriginalSourceWitnesses"].as_array().is_some_and(|a|!a.is_empty()));if !exact_source_request&&!visible&&!answers.iter().any(|r|r["actualAcquiredObligationKind"]=="source-native-counterfactual"||matches!(r["actualSourceObligationState"].as_str(),Some("unresolved-reference-alternatives"|"conditional-source-reference-interpretation-alternative"))){return Ok(None);}let total=answers.len();let selected_occ=answers.iter().flat_map(|x|x["actualSelectedSourceOccurrenceIds"].as_array().into_iter().flatten().filter_map(Value::as_str)).filter(|id|valid(&scene["occurrences"][*id])).collect::<BTreeSet<_>>();let selected_rel=answers.iter().flat_map(|x|x["actualSelectedSourceRelationIds"].as_array().into_iter().flatten().filter_map(Value::as_str)).filter(|id|scene["relations"][*id].is_object()).collect::<BTreeSet<_>>();Ok(Some((json!({"schema":"asterion.control.native-original-source-multi-obligation-interpretation/1","actualOriginalObjective":s.text,"actualOriginalObjectiveSource":s.source,"actualOriginalNativeObjectiveContract":contract,"actualPreparedOriginalNativeSourceGoalScopes":outcome_scopes,"actualSourceInputLanguage":s.language,"actualExplanationSurfaceLanguage":"en","nativeMultilingualExplanationRealizationQualified":false,"actualOriginalObjectiveSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualSelectedSourceOccurrenceIds":selected_occ,"actualSelectedSourceRelationIds":selected_rel,"actualIndependentSourceObligationAnswers":answers,"actualSourceQualifiedObligationCount":accepted,"actualExpressedDistinctObligationCount":total,"actualAllObligationsSourceQualified":accepted==total,"actualOriginalSourceRoots":scene["actualSourceRoots"],"physicalWorldTruthEstablished":false,"newCaptureOrExecutionAuthorized":false}),text.trim().to_owned())))
}

/// Exact same-lease source-reference proof alternatives survive independently.
pub(super) fn surviving_reference_continuity(s:&Interaction,removed:&BTreeSet<String>)->Option<Value>{source_visual_reference_continuation::surviving_reference_continuity(s,removed)}
