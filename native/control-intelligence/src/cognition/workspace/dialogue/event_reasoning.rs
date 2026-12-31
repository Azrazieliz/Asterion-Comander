//! Native source event reasoning over actual admitted clause descriptions.
//! Temporal precedence, overlap, temporal association and reported causal
//! explanations are separately scoped relations. Only strict precedence
//! composes transitively; reported causation is never causal identification.
use super::*;
use std::collections::VecDeque;
#[path="event_reasoning/event_graph.rs"] mod event_graph;
#[path="event_reasoning/causal_counterfactual.rs"] mod causal_counterfactual;
#[path="event_reasoning/topic_narrative.rs"] mod topic_narrative;
#[path="event_reasoning/counterpart_projection.rs"] mod counterpart_projection;
#[path="event_reasoning/contextual_inquiry.rs"] mod contextual_inquiry;
#[path="event_reasoning/temporal_constraints.rs"] mod temporal_constraints;
#[path="event_reasoning/result_validation.rs"] mod result_validation;
#[path="event_reasoning/contextual_relation_learning.rs"] mod contextual_relation_learning;
const SCHEMA:&str="asterion.control.source-event-reasoning/1";
const FIELD:&str="sourceEventConversationFocus";
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
fn subtree(nodes:&[Value],root:u64)->BTreeSet<u64>{let mut ids=BTreeSet::from([root]);let mut frontier=vec![root];while let Some(at)=frontier.pop(){for child in children(nodes,at).filter_map(id){if ids.insert(child){frontier.push(child);}}}ids}
fn projected(graph:&Value,root:u64,ids:&BTreeSet<u64>,excluded:&BTreeSet<u64>)->Value{
 let mut copy=graph.clone();let mut rows=graph["tokens"].as_array().into_iter().flatten().filter(|n|id(n).is_some_and(|i|ids.contains(&i)&&!excluded.contains(&i))).cloned().collect::<Vec<_>>();
 for n in &mut rows{if id(n)==Some(root){n["head"]=json!(0);n["relation"]=json!("root");}}copy["root"]=json!(root);copy["tokens"]=json!(rows);copy
}
#[derive(Clone,Copy,PartialEq,Eq)]
enum Relation{MainBeforeSub,SubBeforeMain,Overlap,TemporalAssociation,SubReportedCause,Contrast}
impl Relation{fn predicate(self)->&'static str{match self{Self::MainBeforeSub|Self::SubBeforeMain=>"event_before",Self::Overlap=>"event_overlap",Self::TemporalAssociation=>"event_temporal_association",Self::SubReportedCause=>"event_reported_cause",Self::Contrast=>"event_reported_contrast"}}fn reverse(self)->bool{matches!(self,Self::SubBeforeMain|Self::SubReportedCause)}}
/// These are compositional grammatical operators (not domain or question
/// phrases). The acquired source parse must place the operator on an actual
/// subordinate event clause with wholly covered predicate roles.
fn connective(n:&Value)->Option<Relation>{if rel(n)!="mark"||!matches!(pos(n),"SCONJ"|"ADP"|"ADV"){return None;}match word(n).to_ascii_lowercase().as_str(){
 "before"=>Some(Relation::MainBeforeSub),"after"=>Some(Relation::SubBeforeMain),"while"=>Some(Relation::Overlap),"when"=>Some(Relation::TemporalAssociation),"because"=>Some(Relation::SubReportedCause),"although"|"though"=>Some(Relation::Contrast),
 // "since", "as", "until" can impose multiple temporal/causal/aspectual
 // readings. Do not select one unless the full construction is represented.
 _=>None
}}
fn original_scope_relation(scope:&Value,parent:u64,child:u64,marker:u64)->Option<Relation>{
 let edge=scope["scopeEdges"].as_array()?.iter().find(|r|r["parentClauseTokenId"].as_u64()==Some(parent)&&r["childClauseTokenId"].as_u64()==Some(child)&&r["actualPredictedAttachment"]=="advcl")?;
 let m=edge["originalOperatorMarkers"].as_array()?.iter().find(|r|r["originalMarker"]["tokenId"].as_u64()==Some(marker))?;
 if !m["originalMarkerModifiers"].as_array()?.is_empty(){return None;}let [meaning]=m["candidateOperatorMeanings"].as_array()?.as_slice()else{return None;};
 match meaning.as_str()?{"main-before-subordinate"=>Some(Relation::MainBeforeSub),"subordinate-before-main"=>Some(Relation::SubBeforeMain),"temporal-overlap"=>Some(Relation::Overlap),"temporal-association"=>Some(Relation::TemporalAssociation),"subordinate-reported-explanation"=>Some(Relation::SubReportedCause),"reported-contrast"|"subordinate-reported-contrast"=>Some(Relation::Contrast),_=>None}
}
fn signature(frame:&Value)->Value{let mut role=frame["roles"].as_array().into_iter().flatten().map(|r|json!({"role":r["role"],"value":r["value"]})).collect::<Vec<_>>();role.sort_by_key(Value::to_string);json!({"predicate":frame["predicate"],"roles":role,"grammaticalTense":frame["grammaticalTense"]})}
fn descriptor(row:&Value,graph:&Value,text:&str)->Value{
 let frame=&row["meaning"]["openEventFrame"];let spans=graph["tokens"].as_array().into_iter().flatten().filter_map(|n|{let a=n["byteSpan"][0].as_u64()?as usize;let b=n["byteSpan"][1].as_u64()?as usize;Some(json!({"span":[a,b],"text":text.get(a..b)?}))}).collect::<Vec<_>>();
 json!({"signature":signature(frame),"eventFrame":frame,"sourceTokens":spans,"sourceRoleWitness":row,"propositionDescriptionNotOccurrenceProof":true})
}
fn event_descriptions(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{let rows=if model.language=="en"{open_dialogue::event_description_candidates(s,model,g,rank,memory,c)?}else{foreign_roles::description_event_candidates(s,model,g,rank,memory,c)?};Ok(rows.into_iter().filter(|r|r["meaning"]["openEventFrame"]["negative"]!=true).collect())}
fn lexical_clauses(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{let scope=super::super::source_requested_operation::semantic_scope_for_graph(s,model,g,0,memory/4,rank==0,cancel)?;lexical_clauses_from_scope(s,model,g,&scope,rank,memory,cancel)}
fn lexical_clauses_from_scope(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,scope:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};let Some(main)=nodes.iter().find(|n|n["head"]==0&&pos(n)=="VERB")else{return Ok(vec![]);};let Some(mid)=id(main)else{return Ok(vec![]);};let all=nodes.iter().filter_map(id).collect::<BTreeSet<_>>();
 let mut readings=vec![];
 let mut contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null);
 if contract.is_object(){contract["originalStructuralScopeGraph"]=scope.clone();}
 for sub in children(nodes,mid).filter(|n|rel(n)=="advcl"&&pos(n)=="VERB"){
  let Some(sid)=id(sub)else{continue;};let markers=children(nodes,sid).filter_map(|n|id(n).and_then(|marker|original_scope_relation(scope,mid,sid,marker)).map(|r|(n,r))).collect::<Vec<_>>();let [(marker,relation)]=markers.as_slice()else{continue;};let Some(marker_id)=id(marker)else{continue;};
  let secondary=subtree(nodes,sid);let primary=all.difference(&secondary).copied().collect::<BTreeSet<_>>();
  let mut marker_ids=BTreeSet::from([marker_id]);marker_ids.extend(children(nodes,marker_id).filter(|q|rel(q)=="fixed").filter_map(id));
  // Multiword markers carry additional scope; the grammar must explicitly
  // account for them instead of discarding words.
  if marker_ids.len()!=1{continue;}
  let first=projected(g,mid,&primary,&BTreeSet::new());let second=projected(g,sid,&secondary,&marker_ids);
  let aa=event_descriptions(s,model,&first,rank,memory/2,cancel)?;
  let bb=event_descriptions(s,model,&second,rank,memory/2,cancel)?;
  for a in &aa{for b in &bb{
   let (left,right)=if relation.reverse(){(descriptor(b,&second,&s.text),descriptor(a,&first,&s.text))}else{(descriptor(a,&first,&s.text),descriptor(b,&second,&s.text))};
   readings.push(json!({"relation":relation.predicate(),"left":left,"right":right,"originalConnective":{"text":word(marker),"sourceSpan":marker["byteSpan"],"dependencyRelation":marker["relation"],"subordinateClauseRoot":sid},"originalDependencyGraph":g,"actualOriginalSourceLanguage":model.language,"originalSourceCoverageComplete":true,"reportedCauseNotIdentifiedCausalEffect":*relation==Relation::SubReportedCause,"originalSourceObligationContract":contract}));
  }}
 }
 Ok(readings)
}
#[derive(Clone,Default)]
struct Event{event:String,predicate:String,roles:BTreeMap<String,Value>,tense:Option<String>,sources:BTreeSet<String>,witnesses:Vec<String>,invalid:bool}
fn events(s:&Interaction)->BTreeMap<String,Event>{
 let mut out=BTreeMap::<String,Event>::new();let negative=s.knowledge.bases.iter().filter(|f|f.atom.negative&&!f.epistemic.conditional()&&f.valid.contains(s.time)&&matches!(f.atom.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense")).map(|f|f.atom.opposite().key()).collect::<BTreeSet<_>>();
 for f in &s.knowledge.bases{if f.epistemic.conditional()||f.atom.negative||!f.valid.contains(s.time)||f.sources.is_empty(){continue;}
  let a=&f.atom;let Some(key)=a.arguments.first().and_then(Value::as_str).filter(|v|v.starts_with("event:"))else{continue;};
  if !matches!(a.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"|"event_source_statement"){continue;}
  let e=out.entry(key.into()).or_default();if negative.contains(&a.key()){e.invalid=true;}e.event=key.into();e.sources.extend(f.sources.iter().cloned());e.witnesses.push(f.id.clone());
  match a.predicate.as_str(){
   "event_relation"=>{let v=a.arguments.get(1).and_then(Value::as_str).unwrap_or("");if !e.predicate.is_empty()&&e.predicate!=v{e.invalid=true;}e.predicate=v.into();},
   "event_argument"=>{if let(Some(role),Some(value))=(a.arguments.get(1).and_then(Value::as_str),a.arguments.get(2)){if e.roles.insert(role.into(),value.clone()).is_some_and(|old|old!=*value){e.invalid=true;}}},
   "event_grammatical_tense"=>{if let Some(v)=a.arguments.get(1).and_then(Value::as_str){if e.tense.replace(v.into()).is_some_and(|old|old!=v){e.invalid=true;}}},_=>{}
  }
 }
 out.retain(|_,e|!e.invalid&&!e.predicate.is_empty()&&e.roles.contains_key("subject"));out
}
fn match_events(s:&Interaction,events:&BTreeMap<String,Event>,desc:&Value,c:&AtomicBool)->Vec<Value>{
 if !referent_context::correction_references_live(s,&desc["sourceRoleWitness"]["meaning"]){return vec![];}let signature=&desc["signature"];let pred=signature["predicate"].as_str().unwrap_or("");let roles=signature["roles"].as_array().map(Vec::as_slice).unwrap_or(&[]);let role=|name:&str|roles.iter().find(|r|r["role"]==name).map(|r|r["value"].clone());let mut mapping=vec![];
 if role_equivalence_learning::has_original_role_mapping(s,pred,2){if let(Some(subject),Some(object))=(role("subject"),role("object")){let original=Atom{predicate:pred.into(),arguments:vec![subject,object],negative:false};if original.validate(true).is_ok(){mapping=role_equivalence_learning::correction_candidates(s,&original,c).into_iter().filter(|v|v["sourceDisjointValidated"]==true&&v["actualAllRoleAndPolarityTransitionsSourcePaired"]==true&&v["actualFiniteSemanticStateClosureComplete"]==true).collect();}}}
 let mut out=vec![];for (id,e)in events{if signature["grammaticalTense"].as_str().is_some_and(|t|e.tense.as_deref()!=Some(t)){continue;}let exact=e.predicate==pred&&roles.iter().all(|r|r["role"].as_str().and_then(|role|e.roles.get(role))==Some(&r["value"]));let projected=mapping.iter().filter(|r|decode::<Atom>(&r["atom"],"source event relation counterpart mapping").ok().is_some_and(|a|!a.negative&&a.predicate==e.predicate&&a.arguments.first()==e.roles.get("subject")&&a.arguments.get(1)==e.roles.get("object"))&&roles.iter().filter(|r|!matches!(r["role"].as_str(),Some("subject"|"object"))).all(|r|r["role"].as_str().and_then(|role|e.roles.get(role))==Some(&r["value"]))).cloned().collect::<Vec<_>>();
  if exact||!projected.is_empty(){out.push(json!({"event":id,"actualOriginalEventDescriptor":signature,"actualRetainedEvent":describe(e),"actualExactNativeDescriptionMatched":exact,"actualSourceQualifiedRoleProjectionWitnesses":projected,"actualPredicateSemanticsNotOccurrenceIdentity":true}));}
 }out
}
fn event_ids(rows:&[Value])->Vec<String>{rows.iter().filter_map(|r|r["event"].as_str().map(str::to_owned)).collect()}
fn event_reference_roots(v:&Value,out:&mut BTreeSet<String>){match v{Value::Object(m)=>for (k,v)in m{if matches!(k.as_str(),"sourceRoots"|"sources"|"fitSources"|"heldoutSources"|"actualOriginalLexicalOriginSources"|"actualOriginalContextSenseSources"){out.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}else if v.is_object()||v.is_array(){event_reference_roots(v,out);}},Value::Array(rows)=>for r in rows{event_reference_roots(r,out)},_=>{}}}

fn event_atoms(desc:&Value)->Result<Vec<Atom>,String>{let atoms=decode::<Vec<Atom>>(&desc["sourceRoleWitness"]["meaning"]["atoms"],"source event description atoms")?;let rows=atoms.into_iter().filter(|a|matches!(a.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"|"event_grammatical_form"|"event_source_statement")).collect::<Vec<_>>();if rows.is_empty(){return Err("E_EVENT: source event description missing".into());}Ok(rows)}
fn event_id(desc:&Value)->Option<String>{desc["eventFrame"]["event"].as_str().map(str::to_owned)}
fn edge_atom(predicate:&str,left:&str,right:&str)->Atom{Atom{predicate:predicate.into(),arguments:vec![json!(left),json!(right)],negative:false}}
fn source_event_answer(s:&mut Interaction,reading:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let Some((proof,text))=super::super::source_event_proof::answer_reading(s,reading,None,grant,cancel)?else{return Ok(false);};
 s.meaning=json!({"act":"source-event-relation-query","composition":SCHEMA,"originalSource":s.source,"sourceEventReading":reading,"sourceEventRelationshipAttributed":true,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-qualified-native-event-proof","actualOriginalSourceEventProof":proof,"eventIdentityNotAssumed":true,"worldTruthEstablished":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":text,"basis":"exact-current-original-source-event-proof"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;Ok(true)
}
fn setup(s:&mut Interaction,mut reading:Value,ask:bool,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let predicate=reading["relation"].as_str().unwrap_or("").to_owned();if predicate.is_empty(){return Ok(false);}
 if ask{
  let event_rows=events(s);let left_refs=match_events(s,&event_rows,&reading["left"],cancel);let right_refs=match_events(s,&event_rows,&reading["right"],cancel);let left=event_ids(&left_refs);let right=event_ids(&right_refs);reading["actualLeftEventReferenceCandidates"]=json!(left_refs);reading["actualRightEventReferenceCandidates"]=json!(right_refs);
  if left.len()!=1||right.len()!=1{
   if source_event_answer(s,&reading,grant,cancel)?{return Ok(true);}
   // Selected original evidence may still be acquired by the ordinary
   // document/perceptual reader. Do not terminate on missing world events.
   if !s.evidence.is_empty(){return Ok(false);}
   let labels=|ids:&[String]|ids.iter().filter_map(|i|event_rows.get(i)).map(|e|json!({"event":e.event,"predicate":e.predicate,"roles":e.roles,"tense":e.tense,"sourceRoots":e.sources})).collect::<Vec<_>>();
   s.meaning=json!({"act":"source-event-relation-query","composition":SCHEMA,"originalSource":s.source,"sourceEventReading":reading,"eventReferenceAmbiguous":left.len()>1||right.len()>1});
   s.answers=json!({"status":"source-event-reference-unresolved","leftCandidates":labels(&left),"rightCandidates":labels(&right),"eventIdentityNotAssumed":true,"externalEffectsAuthorized":false});
   let text=if left.is_empty()||right.is_empty(){"I understand the event relationship you're asking about, but I don't have both occurrences established in the retained source record."}else{"More than one retained occurrence matches your description. Which occurrence do you mean? The temporal or causal answer depends on that identity."};
   s.responses.push(json!({"text":text}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
  }
  let a=edge_atom(&predicate,&left[0],&right[0]);s.meaning=json!({"act":"source-event-relation-query","composition":SCHEMA,"atoms":[a],"originalSource":s.source,"sourceEventReading":reading,"leftEvent":left[0],"rightEvent":right[0],"sourceObligationContract":reading["originalSourceObligationContract"]});
 }else{
  let Some(left)=event_id(&reading["left"])else{return Ok(false);};let Some(right)=event_id(&reading["right"])else{return Ok(false);};
  let mut facts=event_atoms(&reading["left"])?;facts.extend(event_atoms(&reading["right"])?);facts.push(edge_atom(&predicate,&left,&right));
  s.meaning=json!({"act":"assert","composition":SCHEMA,"atoms":facts,"originalSource":s.source,"sourceEventReading":reading,"leftEvent":left,"rightEvent":right,"sourceObligationContract":reading["originalSourceObligationContract"],"ownerAttributedEventStatement":true,"causalIdentificationEstablished":false});
 }
 let mut roots=BTreeSet::from([s.source.clone()]);event_reference_roots(&s.meaning["sourceEventReading"],&mut roots);s.meaning["sourceRoots"]=json!(roots);s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"sourceEventRelationComposed":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;experience(s,"language.source-event-composition",1,Some(true),Value::Null);Ok(true)
}
fn describe_inquiry(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};let Some(main)=nodes.iter().find(|n|n["head"]==0&&pos(n)=="VERB")else{return Ok(vec![]);};let Some(mid)=id(main)else{return Ok(vec![]);};
 let all=nodes.iter().filter_map(id).collect::<BTreeSet<_>>();let mut result=vec![];
 // A why/when interrogative adverb asks about one actual occurrence.
 let wh=children(nodes,mid).filter(|n|rel(n)=="advmod"&&n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))&&matches!(word(n).to_ascii_lowercase().as_str(),"why"|"when")).collect::<Vec<_>>();
 if let [w]=wh.as_slice(){let Some(wid)=id(w)else{return Ok(vec![]);};let excluded=BTreeSet::from([wid]);let g2=projected(g,mid,&all,&excluded);
  for d in event_descriptions(s,model,&g2,rank,memory/2,cancel)?{result.push(json!({"eventInquiry":if word(w).eq_ignore_ascii_case("why"){"reported-explanation"}else{"temporal-context"},"description":descriptor(&d,&g2,&s.text),"originalQuestionOperator":{"sourceText":word(w),"sourceSpan":w["byteSpan"],"acquiredInterrogativeRole":w["tag"]},"originalDependencyGraph":g,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null)}));}
 }
 // An explicitly interrogative event subject asks for an occurrence related
 // to the subordinate described event, not an imaginary predicate answer.
 let generic=model.semantic.as_ref().map(|m|m.lemmas(word(main))).unwrap_or_default().into_iter().chain(std::iter::once(word(main).to_lowercase())).any(|v|matches!(v.as_str(),"happen"|"occur"|"follow"|"precede"));
 if generic&&children(nodes,mid).any(|n|rel(n)=="nsubj"&&n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))){
  for sub in children(nodes,mid).filter(|n|rel(n)=="advcl"&&pos(n)=="VERB"){
   let Some(sid)=id(sub)else{continue;};let markers=children(nodes,sid).filter_map(|n|connective(n).map(|r|(n,r))).collect::<Vec<_>>();let [(mark,relation_kind)]=markers.as_slice()else{continue;};
   let direction=match relation_kind{Relation::MainBeforeSub=>"predecessors",Relation::SubBeforeMain=>"successors",Relation::TemporalAssociation|Relation::Overlap=>"contemporaneous",_=>continue};
   let Some(mark_id)=id(mark)else{continue;};if children(nodes,mark_id).next().is_some(){continue;}let subids=subtree(nodes,sid);let main_ids=all.difference(&subids).copied().collect::<BTreeSet<_>>();
   if nodes.iter().filter(|n|id(n).is_some_and(|i|main_ids.contains(&i)&&i!=mid)).any(|n|!matches!(rel(n),"nsubj"|"aux"|"punct"|"advmod")||rel(n)=="advmod"&&!matches!(word(n).to_ascii_lowercase().as_str(),"usually"|"typically"|"normally"|"next")){continue;}
   let g2=projected(g,sid,&subids,&BTreeSet::from([mark_id]));
   for d in event_descriptions(s,model,&g2,rank,memory/2,cancel)?{
    let general=nodes.iter().filter(|n|id(n).is_some_and(|i|main_ids.contains(&i))).any(|n|matches!(word(n).to_ascii_lowercase().as_str(),"usually"|"typically"|"normally"));
    result.push(json!({"eventInquiry":direction,"description":descriptor(&d,&g2,&s.text),"originalQuestionOperator":{"sourceText":word(mark),"sourceSpan":mark["byteSpan"],"generalizationRequested":general},"originalDependencyGraph":g,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null)}));
   }
  }
 }
 Ok(result)
}
fn setup_inquiry(s:&mut Interaction,mut reading:Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let ev=events(s);let refs=match_events(s,&ev,&reading["description"],cancel);let matches=event_ids(&refs);reading["actualEventReferenceCandidates"]=json!(refs);let kind=reading["eventInquiry"].as_str().unwrap_or("").to_owned();
 // A generalization about event structure may intentionally refer to
 // numerous independent occurrences. An ordinary definite occurrence
 // still requires a unique source-grounded reference.
 let general=reading["originalQuestionOperator"]["generalizationRequested"]==true;
 if matches.is_empty()||matches.len()!=1&&!general{
  if source_event_answer(s,&reading,grant,cancel)?{return Ok(true);}
  if !s.evidence.is_empty(){return Ok(false);}
  s.meaning=json!({"act":"source-event-relation-query","composition":SCHEMA,"originalSource":s.source,"sourceEventReading":reading});
  s.answers=json!({"status":"source-event-reference-unresolved","occurrenceCandidates":matches.iter().filter_map(|i|ev.get(i)).map(describe).collect::<Vec<_>>(),"eventIdentityNotAssumed":true,"externalEffectsAuthorized":false});
  s.responses.push(json!({"text":if matches.is_empty(){"I understand the event description, but I have no matching occurrence in the retained source record."}else{"More than one retained occurrence matches that description. Which occurrence do you mean?"}}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
 }
 s.meaning=json!({"act":"source-event-relation-query","composition":SCHEMA,"atoms":[],"eventInquiry":kind,"targetEvents":matches,"originalSource":s.source,"sourceEventReading":reading,"sourceObligationContract":reading["originalSourceObligationContract"]});
 let mut roots=BTreeSet::from([s.source.clone()]);event_reference_roots(&s.meaning["sourceEventReading"],&mut roots);s.meaning["sourceRoots"]=json!(roots);s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"sourceEventInquiryComposed":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;Ok(true)
}
fn previous_order_inquiry(s:&mut Interaction,model:&control_language_structure::StructureModel,g:&Value,cancel:&AtomicBool,memory:u64,forced_question:bool)->Result<bool,String>{
 if (!forced_question&&!s.text.trim_end().ends_with('?'))||!contextual_inquiry::available(s){return Ok(false);}let focus=&s.discourse[FIELD];let(Some(left),Some(right))=(focus["leftEvent"].as_str(),focus["rightEvent"].as_str())else{return Ok(false);};if left==right||!focus["currentEventScope"].as_array().is_some_and(|v|v.iter().any(|id|id==left)&&v.iter().any(|id|id==right)){return Ok(false);}
 let Some(nodes)=g["tokens"].as_array()else{return Ok(false);};if !nodes.iter().any(|n|n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int")))||nodes.iter().any(|n|pos(n)=="PROPN"){return Ok(false);}
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/2);let mut lexical=BTreeSet::new();for a in ["first","earlier","before","precede"]{for p in ["a","r","v"]{lexical.extend(bank.original_candidates(a,p,cancel)?.into_keys());}}
 let mut witnesses=vec![];for n in nodes.iter().filter(|n|matches!(pos(n),"VERB"|"ADV"|"ADJ")){
  let part=match pos(n){"VERB"=>"v","ADJ"=>"a",_=>"r"};let forms=model.semantic.as_ref().map(|m|m.lemmas(word(n))).unwrap_or_default().into_iter().chain(std::iter::once(word(n).to_lowercase())).collect::<BTreeSet<_>>();
  for f in forms{let ids=bank.original_candidates(&f,part,cancel)?.into_keys().collect::<BTreeSet<_>>();let common=ids.intersection(&lexical).cloned().collect::<Vec<_>>();if !common.is_empty(){witnesses.push(json!({"originalSourceSpan":n["byteSpan"],"sourceLemma":f,"originalTemporalSenseSynsets":common}));}}
 }
 if witnesses.is_empty(){return Ok(false);}
 let ev=events(s);if !ev.contains_key(left)||!ev.contains_key(right){return Ok(false);}
 let target=vec![left.to_owned(),right.to_owned()];let source=focus["source"].clone();let roots=focus["sourceRoots"].clone();
 s.meaning=json!({"act":"source-event-relation-query","composition":SCHEMA,"atoms":[],"eventInquiry":"prior-pair-order","targetEvents":target,"originalSource":s.source,"priorEventFocusSource":source,"actualPriorEventFocusWitness":focus,"actualPriorEventFocusDigest":digest("control.source-prior-event-focus",focus)?,"sourceRoots":roots,"sourceEventReading":{"originalLexicalTemporalInquiry":witnesses,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null)}});
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"priorOccurrenceIdentitiesRevalidated":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();Ok(true)
}
/// The document reader already acquired the exact original structural
/// request contract. Reuse its token IDs, spans, roles and native operator
/// scope instead of running a second syntax analysis after source retrieval.
pub(super) fn from_cached_request_contract(s:&mut Interaction,plan:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<(Value,String)>,String>{
 if !s.text.trim_end().ends_with(['?','？'])||s.evidence.is_empty(){return Ok(None);}
 let Some(contract)=super::super::source_requested_operation::cached_current_contract(s).cloned()else{return Ok(None);};
 let scope=&contract["originalStructuralScopeGraph"];if scope["originalSourceSha256"].as_str().is_some_and(|sha|sha!=asterion_store::persistence::hash(s.text.as_bytes())){return Ok(None);}
 let language=super::super::source_requested_operation::language_for_structure(s,grant)?;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(x)=>x,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(&language,memory)?{Some(p)=>&p.model,None=>return Ok(None)}};
 if contract["sourceStructureRevision"]!=model.revision{return Ok(None);}let mut tokens=Vec::new();
 for t in contract["sourceTokens"].as_array().into_iter().flatten(){let Some(raw)=t["originalText"].as_str()else{return Ok(None);};let Some((lo,hi))=t["originalSpan"][0].as_u64().zip(t["originalSpan"][1].as_u64())else{return Ok(None);};if s.text.get(lo as usize..hi as usize)!=Some(raw){return Ok(None);}
  tokens.push(json!({"id":t["tokenId"],"surface":raw,"byteSpan":[lo,hi],"tag":t["observedStructuralTag"],"head":t["predictedParent"],"relation":t["dependentRole"],"partOfSpeech":t["partOfSpeech"]}));
 }
 let mut proofs=Vec::new();let mut surfaces=Vec::new();for sentence in contract["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten(){
  if sentence["questionPunctuation"]!=true{continue;}let Some((lo,hi))=sentence["byteSpan"][0].as_u64().zip(sentence["byteSpan"][1].as_u64())else{continue;};
  let local=tokens.iter().filter(|t|t["byteSpan"][0].as_u64().zip(t["byteSpan"][1].as_u64()).is_some_and(|(a,b)|a>=lo&&b<=hi)).cloned().collect::<Vec<_>>();if local.is_empty(){continue;}
  let graph=json!({"tokens":local,"root":sentence["root"],"questionPunctuation":true});let mut readings=BTreeMap::<String,Value>::new();
  for r in lexical_clauses_from_scope(s,model,&graph,scope,0,memory/3,cancel)?{let key=json!([r["relation"],r["left"]["signature"],r["right"]["signature"]]).to_string();readings.entry(key).or_insert(r);}
  if readings.is_empty(){for r in describe_inquiry(s,model,&graph,0,memory/3,cancel)?{let key=json!([r["eventInquiry"],r["description"]["signature"],r["originalQuestionOperator"]]).to_string();readings.entry(key).or_insert(r);}}
  if readings.len()!=1{continue;}let mut reading=readings.into_values().next().unwrap();reading["actualOriginalEventRequestByteSpan"]=json!([lo,hi]);reading["actualSharedOriginalRequestStructureContractReused"]=json!(true);
  if let Some((proof,text))=super::super::source_event_proof::answer_reading(s,&reading,Some(plan),grant,cancel)?{proofs.push(proof);if !surfaces.contains(&text){surfaces.push(text);}}
 }
 if proofs.is_empty(){return Ok(None);}Ok(Some((json!({"actualOriginalEventSourceProofs":proofs,"actualCurrentNativeRequestContractReused":true,"originalSourceToWorldTruthPromotion":false,"externalEffectsAuthorized":false}),surfaces.join("
"))))
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{begin_mode(s,grant,cancel,false)}
/// The independent source-clause decoder already established question force
/// from the original full-turn structure; do not require punctuation that
/// belongs to another arm. No original token or scope is synthesized.
pub(super) fn begin_scoped_question(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{begin_mode(s,grant,cancel,true)}
fn begin_mode(s:&mut Interaction,grant:&Value,cancel:&AtomicBool,forced_question:bool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if s.text.len()as u64>memory/128{return Ok(false);}
 let language=super::super::source_requested_operation::language_for_structure(s,grant)?;
 let words=s.text.split(|c:char|!c.is_alphabetic()).map(str::to_ascii_lowercase).collect::<BTreeSet<_>>();let explicit_marker=["before","after","while","when","because","although","though","why","first","earlier","precede"].iter().any(|w|words.contains(*w));let contextual=(forced_question||s.text.trim_end().ends_with(['?','？']))&&contextual_inquiry::available(s);let topic_context=(forced_question||s.text.trim_end().ends_with(['?','？']))&&s.discourse["actualCurrentNativeReadOnlyTopicFrame"]["actualOriginalParentSource"]==s.source;if !explicit_marker&&!contextual&&!topic_context{if language=="en"{return Ok(false);}if let Some(contract)=super::super::source_requested_operation::cached_current_contract(s){let scope=&contract["originalStructuralScopeGraph"];if scope["scopeEdges"].is_array()&&!scope["scopeEdges"].as_array().into_iter().flatten().any(|e|e["originalOperatorMarkers"].as_array().into_iter().flatten().any(|m|m["candidateOperatorMeanings"].as_array().into_iter().flatten().any(|v|matches!(v.as_str(),Some("main-before-subordinate"|"subordinate-before-main"|"temporal-overlap"|"temporal-association"|"subordinate-reported-explanation"|"reported-contrast"))))) {return Ok(false);}}}
 let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(&language,memory)?{Some(p)=>&p.model,None=>return Ok(false)}};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;
 if contextual_inquiry::begin_prerequisite(s,model,&graph,memory,cancel,forced_question)?{return Ok(true);}
 if contextual&&contextual_inquiry::begin(s,model,&graph,memory,cancel,forced_question)?{return Ok(true);}if !explicit_marker{let structural=super::super::source_requested_operation::semantic_scope_for_graph(s,model,&graph,0,memory/4,true,cancel)?;let actual_marker=structural["scopeEdges"].as_array().into_iter().flatten().any(|e|e["originalOperatorMarkers"].as_array().into_iter().flatten().any(|m|m["originalMarker"]["tokenId"].as_u64().zip(e["parentClauseTokenId"].as_u64()).zip(e["childClauseTokenId"].as_u64()).is_some_and(|((id,p),q)|original_scope_relation(&structural,p,q,id).is_some())));if !actual_marker{return Ok(false);}}
 let ask=forced_question||s.text.trim_end().ends_with(['?','？']);let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;let mut candidates=BTreeMap::new();let mut inquiries=BTreeMap::new();let mut graphs=BTreeMap::new();
 for(rank,g)in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){
  for row in event_graph::candidates(s,model,g,rank,memory,cancel)?{graphs.entry(event_graph::key(&row)).or_insert(row);}
  for row in lexical_clauses(s,model,g,rank,memory,cancel)?{let key=json!([row["relation"],row["left"]["signature"],row["right"]["signature"]]).to_string();candidates.entry(key).or_insert(row);}
  if ask{for r in describe_inquiry(s,model,g,rank,memory,cancel)?{let key=json!([r["eventInquiry"],r["description"]["signature"],r["originalQuestionOperator"]["generalizationRequested"]]).to_string();inquiries.entry(key).or_insert(r);}}
 }
 if graphs.len()==1&&inquiries.is_empty(){let old=std::mem::replace(&mut s.language,language.clone());let result=event_graph::setup(s,graphs.into_values().next().unwrap(),ask,grant,cancel);if result.as_ref().is_ok_and(|v|!*v){s.language=old;}return result;}
 if !graphs.is_empty(){return Ok(false);}
 if candidates.len()==1&&inquiries.is_empty(){let old=std::mem::replace(&mut s.language,language.clone());let result=setup(s,candidates.into_values().next().unwrap(),ask,grant,cancel);if result.as_ref().is_ok_and(|v|!*v){s.language=old;}return result;}
 if candidates.is_empty()&&inquiries.len()==1{let old=std::mem::replace(&mut s.language,language.clone());let result=setup_inquiry(s,inquiries.into_values().next().unwrap(),grant,cancel);if result.as_ref().is_ok_and(|v|!*v){s.language=old;}return result;}
 if candidates.is_empty()&&inquiries.is_empty()&&ask{return previous_order_inquiry(s,model,&graph,cancel,memory,forced_question);}
 Ok(false)
}
#[derive(Clone)]
struct Edge{a:String,b:String,sources:BTreeSet<String>,fact:Value}
fn date(v:&Value)->Option<(u32,u32,u32)>{
 let s=v.as_str()?;let mut words=s.split('-');let y=words.next()?;let m=words.next()?;let d=words.next()?;if words.next().is_some()||y.len()!=4||m.len()!=2||d.len()!=2{return None;}let y=y.parse::<u32>().ok()?;let m=m.parse::<u32>().ok()?;let d=d.parse::<u32>().ok()?;let days=match m{1|3|5|7|8|10|12=>31,4|6|9|11=>30,2=>if y%4==0&&(y%100!=0||y%400==0){29}else{28},_=>return None};if y==0||d==0||d>days{return None;}Some((y,m,d))
}
fn edges(s:&Interaction,ev:&BTreeMap<String,Event>,predicate:&str,cancel:&AtomicBool)->Vec<Edge>{
 let mut out=vec![];for f in &s.knowledge.bases{if cancel.load(Ordering::Acquire){break;}if f.atom.predicate!=predicate||f.atom.negative||f.epistemic.conditional()||!f.valid.contains(s.time){continue;}
  let [a,b]=f.atom.arguments.as_slice()else{continue;};let(Some(a),Some(b))=(a.as_str(),b.as_str())else{continue;};if !ev.contains_key(a)||!ev.contains_key(b){continue;}
  // Explicit contrary evidence prevents an edge from being used as a proof
  // of positive ordering through an inconsistent source record.
  if s.knowledge.bases.iter().any(|r|r.atom==f.atom.opposite()&&!r.epistemic.conditional()&&r.valid.contains(s.time)){continue;}
  if out.len()>=4096{break;}out.push(Edge{a:a.into(),b:b.into(),sources:f.sources.iter().cloned().collect(),fact:json!({"fact":f.id,"atom":f.atom,"sources":f.sources,"kind":"original-attributed-event-relation"})});
 }
 if predicate=="event_before"&&ev.len()<=128{
  // Compare exact independently recorded calendar dates only. No timezone,
  // relative date, duration or clock-time assumption is introduced.
  for a in ev.values(){for b in ev.values(){if a.event==b.event{continue;}let(Some(ad),Some(bd))=(a.roles.get("temporal").and_then(date),b.roles.get("temporal").and_then(date))else{continue;};if ad<bd&&out.len()<4096{let sources=a.sources.union(&b.sources).cloned().collect::<BTreeSet<_>>();out.push(Edge{a:a.event.clone(),b:b.event.clone(),sources:sources.clone(),fact:json!({"kind":"exact-calendar-date-order","earlierDate":ad,"laterDate":bd,"earlierEventWitnesses":a.witnesses,"laterEventWitnesses":b.witnesses,"sources":sources,"timezoneAssumed":false})});}}}
 }out
}
fn path(edges:&[Edge],a:&str,b:&str,transitive:bool,cancel:&AtomicBool)->Option<Vec<usize>>{
 let mut queue=VecDeque::from([(a.to_owned(),Vec::<usize>::new())]);let mut seen=BTreeSet::from([a.to_owned()]);
 while let Some((at,p))=queue.pop_front(){if cancel.load(Ordering::Acquire){return None;}for(i,e)in edges.iter().enumerate().filter(|(_,e)|e.a==at){let mut next=p.clone();next.push(i);if e.b==b{return Some(next);}if transitive&&seen.insert(e.b.clone()){queue.push_back((e.b.clone(),next));}}}None
}
fn describe(e:&Event)->Value{json!({"event":e.event,"predicate":e.predicate,"roles":e.roles,"grammaticalTense":e.tense,"sourceRoots":e.sources,"originalFactIds":e.witnesses})}
fn path_receipt(e:&[Edge],p:Option<Vec<usize>>)->Value{if let Some(p)=p{json!({"steps":p.iter().map(|i|&e[*i].fact).collect::<Vec<_>>(),"sourceRoots":p.iter().flat_map(|i|e[*i].sources.iter().cloned()).collect::<BTreeSet<_>>(),"strictTransitiveComposition":p.len()>1})}else{Value::Null}}
fn event_pattern(ev:&BTreeMap<String,Event>,e:&[Edge],targets:&[String],direction:&str)->Vec<Value>{
 let wanted=targets.iter().filter_map(|id|ev.get(id)).map(|r|r.predicate.clone()).collect::<BTreeSet<_>>();
 let mut fit=BTreeMap::<String,Vec<&Edge>>::new();let mut held=vec![];
 let shape=|edge:&Edge|->Option<Value>{let(a,b)=(ev.get(&edge.a)?,ev.get(&edge.b)?);let(anchor,other)=if direction=="predecessors"{(b,a)}else{(a,b)};if !wanted.contains(&anchor.predicate){return None;}let shared=anchor.roles.iter().flat_map(|(ar,av)|other.roles.iter().filter(move|(_,v)|*v==av).map(move|(br,_)|json!([ar,br]))).collect::<Vec<_>>();Some(json!([anchor.predicate,other.predicate,shared]))};
 // Partition by actual source identity *before* grouping or examining
 // outcome type. Held-out rows cannot participate in candidate formation.
 for edge in e{let Some(pattern)=shape(edge)else{continue;};if edge.sources.len()!=1{continue;}let source=edge.sources.first().unwrap();let bucket=source.bytes().fold(2166136261u32,|h,b|(h^b as u32).wrapping_mul(16777619))%3;
  if bucket==0{held.push((edge,pattern));}else{fit.entry(pattern.to_string()).or_default().push(edge);}
 }
 let mut out=vec![];for(key,mut witnesses)in fit{witnesses.sort_by_key(|e|json!([e.sources,e.a,e.b]).to_string());let mut used=BTreeSet::new();let mut independent=vec![];
  for e in witnesses{if e.sources.is_empty()||!used.is_disjoint(&e.sources){continue;}used.extend(e.sources.iter().cloned());independent.push(e);if independent.len()>=8{break;}}
  if independent.len()<2{continue;}let pattern=serde_json::from_str::<Value>(&key).unwrap_or(Value::Null);let mut matching=vec![];let mut differing=vec![];let mut held_roots=BTreeSet::new();
  for(e,actual)in &held{if actual[0]!=pattern[0]||!used.is_disjoint(&e.sources)||!held_roots.is_disjoint(&e.sources){continue;}held_roots.extend(e.sources.iter().cloned());if actual==&pattern{matching.push(json!({"actualEdge":e.fact,"actualPattern":actual}));}else{differing.push(json!({"actualEdge":e.fact,"actualPattern":actual,"notDirectRefutationOfPossiblePattern":true}));}}
  if matching.is_empty(){continue;}
  out.push(json!({"pattern":pattern,"fitSourceWitnesses":independent.iter().map(|e|&e.fact).collect::<Vec<_>>(),"heldoutSourceWitnesses":matching,"heldoutDifferentOutcomes":differing,"sourceDisjointRecurrence":true,"heldoutNotUsedForFormation":true,"populationFrequencyEstablished":false,"hypothesisNotWorldFact":true}));
 }out
}
fn prior_order_text(language:&str,query:&Atom,status:&str,reverse_status:&str)->String{if status=="supported"{match language{"fr"=>"La première occurrence décrite précède la seconde.","de"=>"Das zuerst beschriebene Ereignis liegt vor dem zweiten.","ja"=>"先に説明した出来事は後の出来事より前です。",_=>"The first previously described occurrence precedes the second."}.to_owned()}else if reverse_status=="supported"{match language{"fr"=>"La seconde occurrence décrite précède la première.","de"=>"Das zweite beschriebene Ereignis liegt vor dem ersten.","ja"=>"後に説明した出来事は先の出来事より前です。",_=>"The second previously described occurrence precedes the first."}.to_owned()}else{event_proof_text(language,query,status)}}
fn finish_inquiry(s:&mut Interaction,kind:&str,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let ev=events(s);let targets=s.meaning["targetEvents"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();let reading=&s.meaning["sourceEventReading"];if reading["actualEventReferenceCandidates"].is_array()&&event_ids(&match_events(s,&ev,&reading["description"],cancel))!=targets{reject(s,"source-event-inquiry-reference-changed",Value::Null);return Ok(());}let mut rows=vec![];let mut patterns=vec![];let mut nearest_scope_truncated=false;
 let temporal=temporal_constraints::Snapshot::acquire(s,&ev,grant["memoryBytes"].as_u64().unwrap_or(64<<20),cancel)?;
 if kind=="prior-pair-order"{
  let [a,b]=targets.as_slice()else{return Err("E_EVENT: previous event pair missing".into());};let query=edge_atom("event_before",a,b);let actual=temporal.prove(&query,cancel)?;let reverse=temporal.prove(&edge_atom("event_before",b,a),cancel)?;let status=actual["status"].as_str().unwrap_or("unknown");let text=prior_order_text(&s.language,&query,status,reverse["status"].as_str().unwrap_or("unknown"));
  s.answers=json!({"status":status,"sourceEventReasoning":{"schema":SCHEMA,"targetEvents":targets,"supportPath":actual["actualSupportPath"],"contraryPath":actual["actualContraryPath"],"actualTemporalConstraintProof":actual,"actualReverseOrderProof":reverse,"originalEventFocusReused":true},"closureComplete":s.knowledge.complete(),"externalEffectsAuthorized":false});s.responses.push(json!({"text":text}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(());
 }

 let relation=if matches!(kind,"reported-explanation"|"reported-consequence"){"event_reported_cause"}else if kind=="contemporaneous"{"event_temporal_association"}else{"event_before"};let mut row_bytes=0u64;let row_budget=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/16;let mut remaining=grant["work"].as_u64().unwrap_or(0);let mut omitted_related=0usize;let mut complete_related=true;
 for t in &targets{let Some(target)=ev.get(t)else{continue;};
  if kind=="temporal-context"{for(role,value)in target.roles.iter().filter(|(k,_)|k.as_str()=="temporal"){rows.push(json!({"target":describe(target),"observedTemporalRole":role,"value":value,"sourceRoots":target.sources,"originalWitnesses":target.witnesses}));}}
  for (id,event)in ev.iter().filter(|(id,_)|*id!=t){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: related source event scope".into());}if remaining==0{complete_related=false;nearest_scope_truncated=matches!(kind,"nearest-successor"|"nearest-predecessor");break;}remaining=remaining.saturating_sub(1);
   let pairs=match kind{"reported-explanation"|"predecessors"|"nearest-predecessor"=>vec![(relation,id.as_str(),t.as_str())],"reported-consequence"|"successors"|"nearest-successor"=>vec![(relation,t.as_str(),id.as_str())],"contemporaneous"=>vec![("event_overlap",t.as_str(),id.as_str()),("event_temporal_association",t.as_str(),id.as_str())],"temporal-context"=>vec![("event_before",id.as_str(),t.as_str()),("event_before",t.as_str(),id.as_str()),("event_overlap",t.as_str(),id.as_str())],_=>vec![]};let mut evidence=vec![];
   for (predicate,a,b) in pairs{let proof=temporal.prove(&edge_atom(predicate,a,b),cancel)?;if proof["actualTemporalConstraintGraphComplete"]==false{complete_related=false;}if proof["status"]=="supported"{evidence.push(proof);}}
   if !evidence.is_empty(){let path=evidence[0]["actualSupportPath"].clone();let row=json!({"target":describe(target),"relatedOccurrence":describe(event),"actualPath":path,"actualRelatedRelationProofs":evidence,"relation":kind,"reportedCauseNotIdentifiedCausalEffect":matches!(kind,"reported-explanation"|"reported-consequence")});let extent=crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(4);if row_bytes.saturating_add(extent)>row_budget{omitted_related+=1;complete_related=false;nearest_scope_truncated=matches!(kind,"nearest-successor"|"nearest-predecessor");continue;}row_bytes+=extent;rows.push(row);}
  }
 }
 // Nearest means a minimal element of the actual retained partial order,
 // not mention/sorted-ID order. Compare only current minimal candidates;
 // preserve incomparable and inconsistent relationships. If the renewable
 // grant ends mid-comparison, don't claim nearest among a truncated set.
 if matches!(kind,"nearest-successor"|"nearest-predecessor")&&!nearest_scope_truncated&&complete_related{
  let original=rows.clone();let mut minima=BTreeMap::<String,Vec<usize>>::new();let mut comparisons_complete=true;for (i,row)in original.iter().enumerate(){let Some(id)=row["relatedOccurrence"]["event"].as_str()else{continue;};let Some(t)=row["target"]["event"].as_str()else{continue;};let set=minima.entry(t.into()).or_default();let mut dominated=false;let mut remove=BTreeSet::new();for &j in set.iter(){if remaining<2{comparisons_complete=false;break;}remaining-=2;let other=original[j]["relatedOccurrence"]["event"].as_str().unwrap_or("");let(first,second)=if kind=="nearest-successor"{(other,id)}else{(id,other)};let forward=temporal.prove(&edge_atom("event_before",first,second),cancel)?;let reverse=temporal.prove(&edge_atom("event_before",second,first),cancel)?;if forward["status"]=="supported"&&reverse["status"]!="supported"{dominated=true;break;}if reverse["status"]=="supported"&&forward["status"]!="supported"{remove.insert(j);}}
   if !comparisons_complete{break;}if !dominated{set.retain(|j|!remove.contains(j));set.push(i);}
  }
  if comparisons_complete{let keep=minima.values().flatten().copied().collect::<BTreeSet<_>>();rows=original.into_iter().enumerate().filter(|(i,_)|keep.contains(i)).map(|(_,mut row)|{row["nearestAmongRetainedComparableOccurrences"]=json!(true);row["completeWorldChronologyNotEstablished"]=json!(true);row}).collect();}else{nearest_scope_truncated=true;complete_related=false;}
 }

 // A cause participating in a reported group may contribute to the group's
 // outcome without being an individually sufficient cause. Keep hyperedges
 // intact and include exact original source witness, never flatten to pairs.
 if kind=="reported-consequence"{for f in s.knowledge.bases.iter().filter(|f|!f.atom.negative&&f.atom.predicate=="event_reported_group_relation"&&!f.epistemic.conditional()&&f.valid.contains(s.time)).take(256){if cancel.load(Ordering::Acquire)||rows.len()>=24{break;}if f.atom.arguments.first().and_then(Value::as_str)!=Some("event_reported_cause")||s.knowledge.bases.iter().any(|o|o.atom==f.atom.opposite()&&!o.epistemic.conditional()&&o.valid.contains(s.time)){continue;}let Some(causes)=f.atom.arguments.get(1).and_then(Value::as_array)else{continue;};let Some(effects)=f.atom.arguments.get(2).and_then(Value::as_array)else{continue;};if !causes.iter().any(|v|v.as_str().is_some_and(|id|targets.iter().any(|target|target==id)))||causes.iter().chain(effects).any(|v|v.as_str().is_none_or(|id|!ev.contains_key(id))){continue;}rows.push(json!({"reportedGroupConsequence":{"causeGroup":causes.iter().filter_map(Value::as_str).filter_map(|id|ev.get(id)).map(describe).collect::<Vec<_>>(),"effectGroup":effects.iter().filter_map(Value::as_str).filter_map(|id|ev.get(id)).map(describe).collect::<Vec<_>>(),"actualGroupSourceWitness":f,"individualSufficiencyNotEstablished":true,"groupNotFlattenedIntoPairwiseRelations":true}}));}}
 if s.meaning["sourceEventReading"]["originalQuestionOperator"]["generalizationRequested"]==true&&matches!(kind,"successors"|"predecessors"){let before=edges(s,&ev,"event_before",cancel);patterns=event_pattern(&ev,&before,&targets,kind);}
 let describe_text=|v:&Value|{let role=&v["roles"];let subject=role["subject"].as_str().unwrap_or("");let predicate=v["predicate"].as_str().unwrap_or("");let object=role["object"].as_str().unwrap_or("");format!("{subject} {predicate} {object}").trim().to_owned()};
 let mut text:String=match (s.language.as_str(),rows.is_empty(),kind,nearest_scope_truncated){
 ("fr",true,_,_)=>"Les sources retenues n’établissent pas de relation correspondant à cette occurrence.", ("de",true,_,_)=>"Die vorhandenen Quellen belegen keine passende Ereignisbeziehung.", ("ja",true,_,_)=>"保持された資料では対応する出来事の関係が確認できません。",(_,true,_,_)=>"The retained source record does not establish a matching event relationship.",
 ("fr",false,"reported-explanation",_)=>"Les sources rapportent les explications suivantes :",("de",false,"reported-explanation",_)=>"Die Quellen berichten folgende Erklärungen:",("ja",false,"reported-explanation",_)=>"資料による説明は次のとおりです：",(_,false,"reported-explanation",_)=>"The source record reports these explanations for the occurrence:",
 ("fr",false,"reported-consequence",_)=>"Les sources rapportent les conséquences ou résultats communs suivants :",("de",false,"reported-consequence",_)=>"Die Quellen berichten folgende Konsequenzen oder gemeinsame Ergebnisse:",("ja",false,"reported-consequence",_)=>"資料による結果または共同の結果は次のとおりです：",(_,false,"reported-consequence",_)=>"The source record reports these consequences or joint outcomes:",
 ("fr",false,_,true)=>"La comparaison temporelle reste incomplète ; je ne peux pas établir l’occurrence la plus proche. Voici les occurrences étayées :",("de",false,_,true)=>"Der zeitliche Vergleich ist noch unvollständig; die nächste Begebenheit ist nicht festgestellt. Belegt sind:",("ja",false,_,true)=>"時系列比較が未完了で、最も近い出来事は未確定です。根拠がある関連事象は：",(_,false,_,true)=>"The temporal comparison is incomplete, so I cannot establish which occurrence is nearest. These are supported related occurrences:",
 ("fr",false,"nearest-successor"|"nearest-predecessor",false)=>"Parmi les occurrences comparables conservées, les plus proches sont :",("de",false,"nearest-successor"|"nearest-predecessor",false)=>"Unter den vergleichbaren erfassten Ereignissen sind die nächsten:",("ja",false,"nearest-successor"|"nearest-predecessor",false)=>"保持資料内で比較可能な最も近い出来事は：",(_,false,"nearest-successor"|"nearest-predecessor",false)=>"Among the comparable occurrences in the retained record, the nearest are:",
 ("fr",false,_,_)=>"Les éléments actuels étayent les occurrences ou détails temporels suivants :",("de",false,_,_)=>"Die erfassten Ereignisse belegen folgende Beziehungen oder zeitliche Angaben:",("ja",false,_,_)=>"資料が支持する関連事象や時間的情報は：",_=>"The retained event record supports these related occurrences or temporal details:"}.into();
 for row in &rows{if let Some(v)=row.get("relatedOccurrence"){let body=if let Some(event)=v["event"].as_str(){surface_graph::realize_event(s,event,grant,cancel)?.and_then(|r|r["text"].as_str().map(str::to_owned)).unwrap_or_else(||describe_text(v))}else{describe_text(v)};text.push_str(&format!("\n• {body}"));}else if let Some(group)=row.get("reportedGroupConsequence"){let causes=group["causeGroup"].as_array().into_iter().flatten().map(&describe_text).collect::<Vec<_>>();let effects=group["effectGroup"].as_array().into_iter().flatten().map(&describe_text).collect::<Vec<_>>();text.push_str(&format!("\n• Together, the source attributes {} to {}. It does not establish an individual sufficient cause.",effects.join("; "),causes.join("; ")));}else if let Some(v)=row.get("value"){text.push_str(&format!("\n• Reported time: {v}"));}}
 let ancestry=if kind=="reported-explanation"{event_graph::causal_ancestry(s,&ev,&targets,grant,cancel)?}else{None};
 if let Some((prose,_))=&ancestry{text=prose.clone();}else if matches!(kind,"reported-explanation"|"reported-consequence"){text.push_str("\nThese are attributed relationships, not independently established causal effects.");}
 if !complete_related&&!nearest_scope_truncated{text.push_str("\nThe current retained event search or presentation remains incomplete.");}if !patterns.is_empty(){text.push_str(&format!("\nI found {} recurrent event-role pattern(s) with two independent fit sources and separate held-out source evidence. This supports a provisional generalization, not a universal rule or population frequency.",patterns.len()));}
 s.answers=json!({"status":if rows.is_empty()&&ancestry.is_none(){"unknown"}else{"supported"},"sourceEventReasoning":{"schema":SCHEMA,"reportedExplanationNetwork":ancestry.map(|(_,v)|v),"inquiryKind":kind,"targetEvents":targets,"actualRelatedOccurrences":rows,"sourceDisjointEventPatternHypotheses":patterns,"nearestCandidateScopeTruncated":nearest_scope_truncated,"actualRelatedOccurrenceSearchComplete":complete_related,"actualRelatedOccurrencePresentationOmitted":omitted_related,"causalIdentificationEstablished":false,"unknownIsNotFalse":true},"closureComplete":s.knowledge.complete(),"externalEffectsAuthorized":false});s.responses.push(json!({"text":text}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(())
}
fn event_proof_text(lang:&str,q:&Atom,status:&str)->String{
 let note=match(lang,status,q.negative){("fr","supported",true)=>"Les éléments actuels étayent la négation de la relation demandée.",("de","supported",true)=>"Die aktuellen Belege stützen die Verneinung der gefragten Beziehung.",("ja","supported",true)=>"求められた関係の否定を支持する根拠があります。",(_,"supported",true)=>"The retained evidence supports the negation of the requested relationship.",("fr","supported",false)=>"Les éléments retenus étayent la relation demandée.",("de","supported",false)=>"Die vorhandenen Belege stützen die gefragte Beziehung.",("ja","supported",false)=>"求められた関係を支持する根拠があります。",(_,"supported",false)=>"The retained source evidence supports the requested relationship.",("fr","refuted",_)=>"Les éléments retenus contredisent la relation demandée.",("de","refuted",_)=>"Die vorhandenen Belege widersprechen der gefragten Beziehung.",("ja","refuted",_)=>"求められた関係に反証があります。",(_,"refuted",_)=>"The retained source evidence contradicts the requested relationship.",("fr","inconsistent",_)=>"Les éléments temporels se contredisent ; une seule chronologie ne peut pas être établie.",("de","inconsistent",_)=>"Die Belege widersprechen sich; eine eindeutige Chronologie ist nicht belegt.",("ja","inconsistent",_)=>"根拠が矛盾しており、単一の順序は確定できません。",(_,"inconsistent",_)=>"The source evidence conflicts; one chronology cannot be established.",("fr",_,_)=>"La relation reste non établie ; l’ordre du récit et l’absence d’éléments ne prouvent pas la chronologie.",("de",_,_)=>"Die Beziehung ist nicht belegt; Erwähnungsreihenfolge und fehlende Belege beweisen keine Chronologie.",("ja",_,_)=>"関係は未確定です。言及順や証拠の不足は時系列の証明ではありません。",_=>"The retained evidence does not establish that relationship. Mention order and missing evidence cannot establish chronology."};
 let mut text=note.to_owned();if q.predicate=="event_reported_cause"{text.push_str(match lang{"fr"=>" Il s’agit d’une causalité rapportée, pas d’un effet causal indépendant établi.","de"=>" Es handelt sich um eine berichtete Ursache, nicht um einen unabhängig festgestellten kausalen Effekt.","ja"=>" 報告された因果関係であり、独立して確認された因果効果ではありません。",_=>" This is an attributed causal claim, not an independently identified causal effect."});}text
}
pub(super) fn finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 if s.meaning["eventGraphQuery"]==true{return event_graph::finish(s,grant,cancel);}
 if let Some(kind)=s.meaning["eventInquiry"].as_str().map(str::to_owned){return finish_inquiry(s,&kind,grant,cancel);}
 let q=atoms(&s.meaning)?;let [q]=q.as_slice()else{return Err("E_EVENT: event relation query not singular".into());};let [left,right]=q.arguments.as_slice()else{return Err("E_EVENT: event pair missing".into());};let(Some(left),Some(right))=(left.as_str(),right.as_str())else{return Err("E_EVENT: event identity missing".into());};
 let ev=events(s);let reading=&s.meaning["sourceEventReading"];if reading["actualLeftEventReferenceCandidates"].is_array()&&(event_ids(&match_events(s,&ev,&reading["left"],cancel))!=vec![left.to_owned()]||event_ids(&match_events(s,&ev,&reading["right"],cancel))!=vec![right.to_owned()]){reject(s,"source-event-reference-changed",json!({"actualEarlierOccurrenceReferenceNotReused":true}));return Ok(());}let(Some(a),Some(b))=(ev.get(left),ev.get(right))else{reject(s,"source-event-revoked",json!({"originalReferencePreserved":true}));return Ok(());};
 let proof=if matches!(q.predicate.as_str(),"event_before"|"event_overlap"){temporal_constraints::Snapshot::acquire(s,&ev,grant["memoryBytes"].as_u64().unwrap_or(64<<20),cancel)?.prove(q,cancel)?}else{temporal_constraints::direct_proof(s,q,cancel)?};let status=proof["status"].as_str().unwrap_or("unknown");let support=proof["actualSupportPath"].clone();let opposite=proof["actualContraryPath"].clone();let negative=proof["explicitContraryEvidence"].clone();
 let mut text=event_proof_text(s.language.as_str(),q,status);let learned=if status=="unknown"{match contextual_relation_learning::acquire(s,q,&ev,grant,cancel){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}}else{None};if let Some(report)=&learned{text.push('\n');text.push_str(&contextual_relation_learning::text(&s.language,report));}
 s.answers=json!({"status":status,"sourceEventReasoning":{"schema":SCHEMA,"originalQuery":q,"leftEvent":describe(a),"rightEvent":describe(b),"supportPath":support,"contraryPath":opposite,"explicitContraryEvidence":negative,"causalIdentificationEstablished":false,"actualSourceRulesOnly":true,"actualTemporalConstraintProof":proof,"actualLearnedContextualRelationHypothesis":learned,"unknownIsNotFalse":true},"closureComplete":s.knowledge.complete(),"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":text}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"semantic.source-event-reasoning",1,Some(status=="supported"||status=="refuted"),Value::Null);Ok(())
}
pub(super) fn reply(s:&Interaction)->Option<String>{
 if s.meaning["composition"]!=SCHEMA||s.meaning["act"]!="assert"||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true{return None;}
 let relation=s.meaning["sourceEventReading"]["relation"].as_str()?;Some(match relation{"multi-event-source-graph"=>"I retained the connected source events and their distinct temporal and reported causal relationships. Joint explanations remain grouped.","event_before"=>"I retained the two reported occurrences and their explicitly stated order.","event_reported_cause"=>"I retained the reported events and the explanation you attributed to them; that is not an independently established causal effect.",_=>"I retained the two reported occurrences and their stated relationship."}.into())
}
pub(super) fn observe(s:&mut Interaction){
 if s.phase!="done"||s.meaning["composition"]!=SCHEMA&&!s.meaning["openEventFrame"].is_object(){return;}let mut roots=BTreeSet::from([s.source.clone()]);event_reference_roots(&s.meaning["sourceEventReading"],&mut roots);event_reference_roots(&s.meaning["sourceEventGraph"],&mut roots);
 if let Some(rows)=s.answers["sourceEventReasoning"]["supportPath"]["sourceRoots"].as_array(){roots.extend(rows.iter().filter_map(Value::as_str).map(str::to_owned));}
 let ev=events(s);for key in ["leftEvent","rightEvent"]{if let Some(r)=s.meaning[key].as_str().and_then(|id|ev.get(id)){roots.extend(r.sources.iter().cloned());}}for id in s.meaning["targetEvents"].as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(r)=ev.get(id){roots.extend(r.sources.iter().cloned());}}
 let mut topical=s.meaning["targetEvents"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|ev.contains_key(*id)).map(str::to_owned).collect::<Vec<_>>();
 for key in ["leftEvent","rightEvent"]{if let Some(id)=s.meaning[key].as_str().filter(|id|ev.contains_key(*id)){if !topical.iter().any(|r|r==id){topical.push(id.into());}}}
 if let Some(id)=s.meaning["openEventFrame"]["event"].as_str().filter(|id|ev.contains_key(*id)){if !topical.iter().any(|r|r==id){topical.push(id.into());}}
 let mut history=s.discourse[FIELD]["occurrenceHistory"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|ev.contains_key(*id)).map(str::to_owned).collect::<Vec<_>>();
 let old_history=history.clone();for id in &topical{history.retain(|v|v!=id);history.insert(0,id.clone());}let memory=if s.meaning_memory_grant==0{64<<20}else{s.meaning_memory_grant};if crate::cognition::workspace::serialized_extent(&history).ok().is_none_or(|v|v.saturating_mul(8)>memory/16){history=old_history;s.answers["actualEventHistoryRetentionDeferred"]=json!(true);}
 for id in &history{if let Some(e)=ev.get(id){roots.extend(e.sources.iter().cloned());}}
 let left=topical.first().or_else(||history.get(1));let right=topical.get(1).or_else(||history.iter().find(|id|Some(*id)!=left));let mut focus=json!({"schema":SCHEMA,"source":s.source,"leftEvent":left,"rightEvent":right,"currentEventScope":topical,"occurrenceHistory":history,"sourceRoots":roots,"originalSourceEventReading":s.meaning["sourceEventReading"],"mentionOrderNotChronology":true,"worldFactsAssertedByFocus":false});contextual_relation_learning::preserve_focus(s,&mut focus);s.discourse[FIELD]=focus;
}
fn focus_roots(s:&Interaction)->BTreeSet<String>{s.discourse[FIELD]["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let mut out=focus_roots(s);out.extend(contextual_relation_learning::roots(s));out}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{let mut focus=if focus_roots(s).is_disjoint(removed){s.discourse[FIELD].clone()}else{Value::Null};contextual_relation_learning::survive(s,removed,&mut focus);focus}

/// Retrieve actual source event evidence from another participant's
/// perspective. Shared lexical gloss/source concepts nominate relevance,
/// not an inverse logical rule. A related source event may help answer an
/// ordinary question even when its exact requested predicate is unknown.
pub(super) fn perspective_evidence(s:&Interaction,q:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<(String,Value)>,String>{
 if let Some(counterpart)=counterpart_projection::compose(s,q,grant,cancel)?{return Ok(Some(counterpart));}
 if q.arguments.len()!=2||q.predicate.starts_with("event_")||q.predicate.contains(':'){return Ok(None);}
 let (entity,fixed)=match(q.arguments[0].as_str(),q.arguments[1].as_str()){
  (Some(x),None)if !semantic::variables(&q.arguments[1]).is_empty()=>(x,0),
  (None,Some(x))if !semantic::variables(&q.arguments[0]).is_empty()=>(x,1),_=>return Ok(None)};
 let ev=events(s);if ev.is_empty(){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/3);
 let query=bank.lookup(&q.predicate,Some("VERB"),&s.text,cancel)?;if query["senses"].as_array().is_none_or(Vec::is_empty){return Ok(None);}
 let gloss=|r:&Value|r["originalSynset"]["definition"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(|x|x.split(|c:char|!c.is_alphabetic())).filter(|w|w.len()>=6&&!matches!(*w,"someone"|"something"|"person"|"another"|"become"|"having"|"without"|"especially")).map(str::to_lowercase).collect::<BTreeSet<_>>();
 let mut reports=vec![];let mut labels=vec![];
 for e in ev.values().filter(|e|e.roles.values().any(|v|v.as_str()==Some(entity))).take(24){
  if cancel.load(Ordering::Acquire){break;}
  let actual=bank.lookup(&e.predicate,Some("VERB"),&s.text,cancel)?;let mut lexical=vec![];
  for a in query["senses"].as_array().into_iter().flatten().take(6){for b in actual["senses"].as_array().into_iter().flatten().take(6){
   let same=a["lexicalSense"]["synset"]==b["lexicalSense"]["synset"];let aa=gloss(a);let bb=gloss(b);let shared=aa.intersection(&bb).cloned().collect::<Vec<_>>();
   if same||!shared.is_empty(){lexical.push(json!({"queryOriginalSense":a,"actualEventOriginalSense":b,"sameOriginalSynset":same,"sharedDistinctiveOriginalGlossTerms":shared,"roleEquivalenceOrInverseNotEstablished":true}));}
  }}
  if lexical.is_empty(){continue;}
  let fixed_roles=e.roles.iter().filter(|(_,v)|v.as_str()==Some(entity)).map(|(k,_)|k.clone()).collect::<Vec<_>>();
  let mut candidates=vec![];if fixed==0&&fixed_roles.iter().any(|r|r=="subject"||r.starts_with("oblique:")||r=="indirect-object"){if let Some(v)=e.roles.get("object").filter(|v|v.as_str()!=Some(entity)){candidates.push(v.clone());}}
  if fixed==1&&fixed_roles.iter().any(|r|r=="object"||r.starts_with("oblique:")||r=="indirect-object"){if let Some(v)=e.roles.get("subject").filter(|v|v.as_str()!=Some(entity)){candidates.push(v.clone());}}
  if candidates.is_empty(){continue;}
  let text=surface_graph::realize_event(s,&e.event,grant,cancel)?.and_then(|r|r["text"].as_str().map(str::to_owned)).or_else(||s.knowledge.bases.iter().find(|f|f.atom.predicate=="event_source_statement"&&f.atom.arguments.first().and_then(Value::as_str)==Some(e.event.as_str())).and_then(|f|f.atom.arguments.get(1)).and_then(Value::as_str).map(str::to_owned)).unwrap_or_else(||format!("{} {} {}",e.roles["subject"].as_str().unwrap_or(""),e.predicate,e.roles.get("object").and_then(Value::as_str).unwrap_or("")));
  labels.push(text.clone());let mut related=vec![];
  if let Some(subject)=e.roles.get("subject"){for f in s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)&&f.atom.predicate==e.predicate&&f.atom.arguments.first()==Some(subject)&&f.atom.arguments.len()==2).take(16){
   if e.roles.get("object")==f.atom.arguments.get(1)||s.knowledge.query(&f.atom,s.time)?["status"]!="supported"{continue;}let rendered=realize_scoped_leaf(s,&json!(f.atom),grant,cancel)?.unwrap_or_else(||format!("{} {} {}",subject.as_str().unwrap_or(""),f.atom.predicate,f.atom.arguments[1].as_str().unwrap_or("")));
   related.push(json!({"separateActualSourceFact":{"id":f.id,"atom":f.atom,"sources":f.sources},"surface":rendered,"eventRecipientNotInferredForSeparateFact":true}));
  }}
  if !related.is_empty(){let separate=related.iter().filter_map(|r|r["surface"].as_str()).collect::<Vec<_>>().join(" ");labels.push(format!("Separate statements about the same source subject and relation: {separate} Their recipient role was not explicitly established by this event."));}
  reports.push(json!({"actualSourceEvent":describe(e),"queryFixedParticipantRoles":fixed_roles,"possibleAnswerParticipantsFromActualEvent":candidates,"originalLexicalRelationEvidence":lexical,"originalEventSurface":text,"relatedSeparateCurrentSourceStatements":related,"perspectiveRelationHypothesisOnly":true,"inverseOrPermissionNotInferred":true}));if reports.len()>=4{break;}
 }
 if reports.is_empty(){return Ok(None);}
 let text=format!("The closest actual source relationships are: {} These describe the recorded events; the exact relationship in your question remains unverified.",labels.join(" "));
 Ok(Some((text,json!({"originalUnresolvedQuery":q,"relatedActualSourceEvents":reports,"sourceEventPerspectiveProposalOnly":true,"actualOriginalQueryTruthUnchanged":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false}))))
}
pub(super) fn perspective_query(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if s.answers["status"]!="unknown"||s.answers["closureComplete"]!=true||s.meaning["act"]!="query"{return Ok(false);}
 let atoms=atoms(&s.meaning)?;let [q]=atoms.as_slice()else{return Ok(false);};let Some((text,proof))=perspective_evidence(s,q,grant,cancel)?else{return Ok(false);};
 s.answers["sourceEventPerspectiveEvidence"]=proof;s.responses.push(json!({"text":text,"basis":"source-related-event-perspective"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}

pub(super) fn contextual_counterfactual(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{causal_counterfactual::compare(s,grant,cancel)}

pub(super) fn topic_narrative(s:&Interaction,topics:&BTreeSet<String>,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{topic_narrative::compose(s,topics,grant,cancel)}

/// Compose an exact projected event pair in a larger Boolean inquiry.
/// Source descriptors identify a unique retained occurrence or preserve the
/// alternatives; the temporal/causal relationship itself is not asserted.
pub(super) fn composed_query_readings(s:&Interaction,model:&control_language_structure::StructureModel,graph:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let ev=events(s);let mut out=vec![];
 for mut row in lexical_clauses(s,model,graph,rank,memory,cancel)?{
  let left_refs=match_events(s,&ev,&row["left"],cancel);let right_refs=match_events(s,&ev,&row["right"],cancel);let left=event_ids(&left_refs);let right=event_ids(&right_refs);row["actualLeftEventReferenceCandidates"]=json!(left_refs);row["actualRightEventReferenceCandidates"]=json!(right_refs);let mut atoms=vec![];let mut unresolved=vec![];
  if let ([a],[b])=(left.as_slice(),right.as_slice()){if let Some(pred)=row["relation"].as_str(){atoms.push(edge_atom(pred,a,b));}}
  else{unresolved.push(json!({"leftCandidateOccurrences":left,"rightCandidateOccurrences":right,"occurrenceIdentityNotAssumed":true}));}
  let mut roots=BTreeSet::new();event_reference_roots(&row,&mut roots);row["sourceRoots"]=json!(roots);out.push(json!({"actualEventRelationAtoms":atoms,"actualUnresolvedEventDescriptions":unresolved,"actualOriginalEventReferenceSourceRoots":roots,"originalSourceEventReading":row,"causalIdentificationEstablished":false}));
 }
 Ok(out)
}
pub(super) fn composed_relation_proof(s:&Interaction,a:&Atom,cancel:&AtomicBool)->Result<Value,String>{let ev=events(s);let [left,right]=a.arguments.as_slice()else{return Ok(json!({"status":"unknown"}));};let(Some(left),Some(right))=(left.as_str(),right.as_str())else{return Ok(json!({"status":"unknown"}));};if !ev.contains_key(left)||!ev.contains_key(right){return Ok(json!({"status":"unknown","eventOccurrenceMissing":true}));}if matches!(a.predicate.as_str(),"event_before"|"event_overlap"){let memory=if s.meaning_memory_grant==0{64<<20}else{s.meaning_memory_grant};temporal_constraints::Snapshot::acquire(s,&ev,memory,cancel)?.prove(a,cancel)}else{temporal_constraints::direct_proof(s,a,cancel)}}

/// Evaluate the actual retained event relation in a condition. Temporal
/// constraint closure and direct reported cause/contrast use the same
/// source evidence as ordinary inquiry; no causal identification inferred.
pub(super) fn condition_relation_proof(s:&Interaction,a:&Atom,grant:&Value,remaining:&mut u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if !matches!(a.predicate.as_str(),"event_before"|"event_overlap"|"event_temporal_association"|"event_reported_cause"|"event_reported_contrast"){return Ok(None);}
 let [left,right]=a.arguments.as_slice()else{return Ok(None);};let(Some(left),Some(right))=(left.as_str(),right.as_str())else{return Ok(None);};
 // Reserve a conservative complete graph scan/traversal budget before
 // acquiring the source occurrence/constraint graph. This is a work
 // reservation, not a measured runtime or confidence statistic.
 let reservation=(s.knowledge.bases.len()as u64).saturating_mul(32).saturating_add(32);if reservation>*remaining||c.load(Ordering::Acquire){return Ok(None);}*remaining=remaining.saturating_sub(reservation);
 let ev=events(s);if !ev.contains_key(left)||!ev.contains_key(right){return Ok(None);}
 let temporal=matches!(a.predicate.as_str(),"event_before"|"event_overlap");
 let proof=if temporal{temporal_constraints::Snapshot::acquire(s,&ev,grant["memoryBytes"].as_u64().unwrap_or(64<<20),c)?.prove(a,c)?}else{temporal_constraints::direct_proof(s,a,c)?};
 if proof["originalRelation"]!=json!(a)||proof["actualOriginalQueryPolarityPreserved"]!=true||proof["absenceIsFalse"]!=false||proof["causalIdentificationEstablished"]!=false||temporal&&proof["actualTemporalConstraintGraphComplete"]!=true{return Ok(None);}
 for path in [&proof["actualSupportPath"],&proof["actualContraryPath"]]{if !path.is_null()&&path["sourceRoots"].as_array().is_none_or(Vec::is_empty){return Ok(None);}}
 Ok(Some(json!({"query":a,"status":proof["status"],"closureComplete":true,"actualOriginalEventConditionProof":proof,"actualOriginalEventRelationScopePreserved":true,"absenceIsFalse":false,"externalEffectsAuthorized":false})))
}
pub(super) fn validated_result(s:&Interaction,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{match result_validation::validate(s,grant,c){Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),result=>result}}
