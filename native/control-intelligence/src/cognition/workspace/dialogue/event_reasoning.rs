//! Native source event reasoning over actual admitted clause descriptions.
//! Temporal precedence, overlap, temporal association and reported causal
//! explanations are separately scoped relations. Only strict precedence
//! composes transitively; reported causation is never causal identification.
use super::*;
use std::collections::VecDeque;
mod event_graph;
mod causal_counterfactual;
mod topic_narrative;
mod counterpart_projection;
mod contextual_inquiry;
const SCHEMA:&str="asterion.control.source-event-reasoning/1";
const FIELD:&str="sourceEventConversationFocus";
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
fn subtree(nodes:&[Value],root:u64)->BTreeSet<u64>{let mut ids=BTreeSet::from([root]);for _ in 0..32{let old=ids.clone();ids.extend(nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|h|old.contains(&h))).filter_map(id));if old==ids{break;}}ids}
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
fn lexical_clauses(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{let scope=control_language_structure::conceptual_roles::structural_scope(model,g,&s.text,0)?;lexical_clauses_from_scope(s,model,g,&scope,rank,memory,cancel)}
fn lexical_clauses_from_scope(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,scope:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};let Some(main)=nodes.iter().find(|n|n["head"]==0&&pos(n)=="VERB")else{return Ok(vec![]);};let Some(mid)=id(main)else{return Ok(vec![]);};let all=nodes.iter().filter_map(id).collect::<BTreeSet<_>>();
 let mut readings=vec![];
 for sub in children(nodes,mid).filter(|n|rel(n)=="advcl"&&pos(n)=="VERB"){
  let Some(sid)=id(sub)else{continue;};let markers=children(nodes,sid).filter_map(|n|id(n).and_then(|marker|original_scope_relation(scope,mid,sid,marker)).map(|r|(n,r))).collect::<Vec<_>>();let [(marker,relation)]=markers.as_slice()else{continue;};let Some(marker_id)=id(marker)else{continue;};
  let secondary=subtree(nodes,sid);let primary=all.difference(&secondary).copied().collect::<BTreeSet<_>>();
  let mut marker_ids=BTreeSet::from([marker_id]);marker_ids.extend(children(nodes,marker_id).filter(|q|rel(q)=="fixed").filter_map(id));
  // Multiword markers carry additional scope; the grammar must explicitly
  // account for them instead of discarding words.
  if marker_ids.len()!=1{continue;}
  let first=projected(g,mid,&primary,&BTreeSet::new());let second=projected(g,sid,&secondary,&marker_ids);
  let aa=open_dialogue::event_description_candidates(s,model,&first,rank,memory/2,cancel)?;
  let bb=open_dialogue::event_description_candidates(s,model,&second,rank,memory/2,cancel)?;
  for a in &aa{for b in &bb{
   let (left,right)=if relation.reverse(){(descriptor(b,&second,&s.text),descriptor(a,&first,&s.text))}else{(descriptor(a,&first,&s.text),descriptor(b,&second,&s.text))};
   readings.push(json!({"relation":relation.predicate(),"left":left,"right":right,"originalConnective":{"text":word(marker),"sourceSpan":marker["byteSpan"],"dependencyRelation":marker["relation"],"subordinateClauseRoot":sid},"originalDependencyGraph":g,"originalSourceCoverageComplete":true,"reportedCauseNotIdentifiedCausalEffect":*relation==Relation::SubReportedCause,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null)}));
  }}
 }
 Ok(readings)
}
#[derive(Clone,Default)]
struct Event{event:String,predicate:String,roles:BTreeMap<String,Value>,tense:Option<String>,sources:BTreeSet<String>,witnesses:Vec<String>,invalid:bool}
fn events(s:&Interaction)->BTreeMap<String,Event>{
 let mut out=BTreeMap::<String,Event>::new();
 for f in &s.knowledge.bases{if f.epistemic.conditional()||f.atom.negative||!f.valid.contains(s.time)||f.sources.is_empty(){continue;}
  let a=&f.atom;let Some(key)=a.arguments.first().and_then(Value::as_str).filter(|v|v.starts_with("event:"))else{continue;};
  if !matches!(a.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"|"event_source_statement"){continue;}
  let e=out.entry(key.into()).or_default();e.event=key.into();e.sources.extend(f.sources.iter().cloned());e.witnesses.push(f.id.clone());
  match a.predicate.as_str(){
   "event_relation"=>{let v=a.arguments.get(1).and_then(Value::as_str).unwrap_or("");if !e.predicate.is_empty()&&e.predicate!=v{e.invalid=true;}e.predicate=v.into();},
   "event_argument"=>{if let(Some(role),Some(value))=(a.arguments.get(1).and_then(Value::as_str),a.arguments.get(2)){if e.roles.insert(role.into(),value.clone()).is_some_and(|old|old!=*value){e.invalid=true;}}},
   "event_grammatical_tense"=>{if let Some(v)=a.arguments.get(1).and_then(Value::as_str){if e.tense.replace(v.into()).is_some_and(|old|old!=v){e.invalid=true;}}},_=>{}
  }
 }
 out.retain(|_,e|!e.invalid&&!e.predicate.is_empty()&&e.roles.contains_key("subject"));out
}
fn match_events(events:&BTreeMap<String,Event>,desc:&Value)->Vec<String>{
 let signature=&desc["signature"];events.iter().filter(|(_,e)|e.predicate==signature["predicate"].as_str().unwrap_or("")&&signature["grammaticalTense"].as_str().is_none_or(|t|e.tense.as_deref()==Some(t))&&signature["roles"].as_array().into_iter().flatten().all(|r|r["role"].as_str().and_then(|role|e.roles.get(role))==Some(&r["value"]))).map(|(id,_)|id.clone()).collect()
}
fn event_atoms(desc:&Value)->Result<Vec<Atom>,String>{let atoms=decode::<Vec<Atom>>(&desc["sourceRoleWitness"]["meaning"]["atoms"],"source event description atoms")?;let rows=atoms.into_iter().filter(|a|matches!(a.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"|"event_source_statement")).collect::<Vec<_>>();if rows.is_empty(){return Err("E_EVENT: source event description missing".into());}Ok(rows)}
fn event_id(desc:&Value)->Option<String>{desc["eventFrame"]["event"].as_str().map(str::to_owned)}
fn edge_atom(predicate:&str,left:&str,right:&str)->Atom{Atom{predicate:predicate.into(),arguments:vec![json!(left),json!(right)],negative:false}}
fn source_event_answer(s:&mut Interaction,reading:&Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let Some((proof,text))=super::super::source_event_proof::answer_reading(s,reading,None,grant,cancel)?else{return Ok(false);};
 s.meaning=json!({"act":"source-event-relation-query","composition":SCHEMA,"originalSource":s.source,"sourceEventReading":reading,"sourceEventRelationshipAttributed":true,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-qualified-native-event-proof","actualOriginalSourceEventProof":proof,"eventIdentityNotAssumed":true,"worldTruthEstablished":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":text,"basis":"exact-current-original-source-event-proof"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;Ok(true)
}
fn setup(s:&mut Interaction,reading:Value,ask:bool,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let predicate=reading["relation"].as_str().unwrap_or("").to_owned();if predicate.is_empty(){return Ok(false);}
 if ask{
  let event_rows=events(s);let left=match_events(&event_rows,&reading["left"]);let right=match_events(&event_rows,&reading["right"]);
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
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"sourceEventRelationComposed":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;experience(s,"language.source-event-composition",1,Some(true),Value::Null);Ok(true)
}
fn describe_inquiry(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};let Some(main)=nodes.iter().find(|n|n["head"]==0&&pos(n)=="VERB")else{return Ok(vec![]);};let Some(mid)=id(main)else{return Ok(vec![]);};
 let all=nodes.iter().filter_map(id).collect::<BTreeSet<_>>();let mut result=vec![];
 // A why/when interrogative adverb asks about one actual occurrence.
 let wh=children(nodes,mid).filter(|n|rel(n)=="advmod"&&n["tag"].as_str().is_some_and(|t|t.contains("PronType=Int"))&&matches!(word(n).to_ascii_lowercase().as_str(),"why"|"when")).collect::<Vec<_>>();
 if let [w]=wh.as_slice(){let Some(wid)=id(w)else{return Ok(vec![]);};let excluded=BTreeSet::from([wid]);let g2=projected(g,mid,&all,&excluded);
  for d in open_dialogue::event_description_candidates(s,model,&g2,rank,memory/2,cancel)?{result.push(json!({"eventInquiry":if word(w).eq_ignore_ascii_case("why"){"reported-explanation"}else{"temporal-context"},"description":descriptor(&d,&g2,&s.text),"originalQuestionOperator":{"sourceText":word(w),"sourceSpan":w["byteSpan"],"acquiredInterrogativeRole":w["tag"]},"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null)}));}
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
   for d in open_dialogue::event_description_candidates(s,model,&g2,rank,memory/2,cancel)?{
    let general=nodes.iter().filter(|n|id(n).is_some_and(|i|main_ids.contains(&i))).any(|n|matches!(word(n).to_ascii_lowercase().as_str(),"usually"|"typically"|"normally"));
    result.push(json!({"eventInquiry":direction,"description":descriptor(&d,&g2,&s.text),"originalQuestionOperator":{"sourceText":word(mark),"sourceSpan":mark["byteSpan"],"generalizationRequested":general},"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null)}));
   }
  }
 }
 Ok(result)
}
fn setup_inquiry(s:&mut Interaction,reading:Value,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let ev=events(s);let matches=match_events(&ev,&reading["description"]);let kind=reading["eventInquiry"].as_str().unwrap_or("").to_owned();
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
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"sourceEventInquiryComposed":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;Ok(true)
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
 s.meaning=json!({"act":"source-event-relation-query","composition":SCHEMA,"atoms":[],"eventInquiry":"prior-pair-order","targetEvents":target,"originalSource":s.source,"priorEventFocusSource":source,"sourceRoots":roots,"sourceEventReading":{"originalLexicalTemporalInquiry":witnesses,"originalSourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null)}});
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
 let words=s.text.split(|c:char|!c.is_alphabetic()).map(str::to_ascii_lowercase).collect::<BTreeSet<_>>();let explicit_marker=["before","after","while","when","because","although","though","why","first","earlier","precede"].iter().any(|w|words.contains(*w));let contextual=(forced_question||s.text.trim_end().ends_with('?'))&&contextual_inquiry::available(s);if !explicit_marker&&!contextual&&(language=="en"||s.evidence.is_empty()){return Ok(false);}
 let model=if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}}else{match control_language_structure::multilingual_pack::get(&language,memory)?{Some(p)=>&p.model,None=>return Ok(false)}};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;
 if contextual&&contextual_inquiry::begin(s,model,&graph,memory,cancel,forced_question)?{return Ok(true);}if !explicit_marker{let structural=control_language_structure::conceptual_roles::structural_scope(model,&graph,&s.text,0)?;let actual_marker=structural["scopeEdges"].as_array().into_iter().flatten().any(|e|e["originalOperatorMarkers"].as_array().into_iter().flatten().any(|m|m["originalMarker"]["tokenId"].as_u64().zip(e["parentClauseTokenId"].as_u64()).zip(e["childClauseTokenId"].as_u64()).is_some_and(|((id,p),q)|original_scope_relation(&structural,p,q,id).is_some())));if !actual_marker{return Ok(false);}}
 let ask=forced_question||s.text.trim_end().ends_with('?');let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;let mut candidates=BTreeMap::new();let mut inquiries=BTreeMap::new();let mut graphs=BTreeMap::new();
 for(rank,g)in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){
  for row in event_graph::candidates(s,model,g,rank,memory,cancel)?{graphs.entry(event_graph::key(&row)).or_insert(row);}
  for row in lexical_clauses(s,model,g,rank,memory,cancel)?{let key=json!([row["relation"],row["left"]["signature"],row["right"]["signature"]]).to_string();candidates.entry(key).or_insert(row);}
  if ask{for r in describe_inquiry(s,model,g,rank,memory,cancel)?{let key=json!([r["eventInquiry"],r["description"]["signature"],r["originalQuestionOperator"]["generalizationRequested"]]).to_string();inquiries.entry(key).or_insert(r);}}
 }
 if graphs.len()==1&&inquiries.is_empty(){return event_graph::setup(s,graphs.into_values().next().unwrap(),ask,grant,cancel);}
 if !graphs.is_empty(){return Ok(false);}
 if candidates.len()==1&&inquiries.is_empty(){return setup(s,candidates.into_values().next().unwrap(),ask,grant,cancel);}
 if candidates.is_empty()&&inquiries.len()==1{return setup_inquiry(s,inquiries.into_values().next().unwrap(),grant,cancel);}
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
fn finish_inquiry(s:&mut Interaction,kind:&str,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let ev=events(s);let targets=s.meaning["targetEvents"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<Vec<_>>();let mut rows=vec![];let mut patterns=vec![];let mut nearest_scope_truncated=false;
 let before=edges(s,&ev,"event_before",cancel);
 if kind=="prior-pair-order"{
  let [a,b]=targets.as_slice()else{return Err("E_EVENT: previous event pair missing".into());};let ab=path(&before,a,b,true,cancel);let ba=path(&before,b,a,true,cancel);
  let status=match(ab.is_some(),ba.is_some()){(true,false)=>"supported",(false,true)=>"refuted",(true,true)=>"inconsistent",_=>"unknown"};
  let text=match status{"supported"=>"The first previously described occurrence precedes the second.","refuted"=>"The second previously described occurrence precedes the first.","inconsistent"=>"The retained chronology contains conflicting precedence paths.",_=>"The retained source evidence does not establish which occurrence came first."};
  s.answers=json!({"status":status,"sourceEventReasoning":{"schema":SCHEMA,"targetEvents":targets,"supportPath":path_receipt(&before,ab),"contraryPath":path_receipt(&before,ba),"originalEventFocusReused":true},"closureComplete":s.knowledge.complete(),"externalEffectsAuthorized":false});s.responses.push(json!({"text":text}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(());
 }
 let relation=if matches!(kind,"reported-explanation"|"reported-consequence"){"event_reported_cause"}else if kind=="contemporaneous"{"event_temporal_association"}else{"event_before"};let mut e=if relation=="event_before"{before.clone()}else{edges(s,&ev,relation,cancel)};
 if kind=="contemporaneous"{e.extend(edges(s,&ev,"event_overlap",cancel));}
 for t in &targets{let Some(target)=ev.get(t)else{continue;};
  if kind=="temporal-context"{for(role,value)in target.roles.iter().filter(|(k,_)|k.as_str()=="temporal"){rows.push(json!({"target":describe(target),"observedTemporalRole":role,"value":value,"sourceRoots":target.sources,"originalWitnesses":target.witnesses}));}}
  for (id,event)in ev.iter().filter(|(id,_)|*id!=t){
   let p=match kind{"reported-explanation"|"predecessors"|"nearest-predecessor"=>path(&e,id,t,kind!="reported-explanation",cancel),"reported-consequence"=>path(&e,t,id,false,cancel),"successors"|"nearest-successor"=>path(&e,t,id,true,cancel),"contemporaneous"=>path(&e,t,id,false,cancel).or_else(||path(&e,id,t,false,cancel)),"temporal-context"=>path(&before,id,t,true,cancel).or_else(||path(&before,t,id,true,cancel)),_=>None};
   if let Some(p)=p{rows.push(json!({"target":describe(target),"relatedOccurrence":describe(event),"actualPath":path_receipt(if kind=="temporal-context"{&before}else{&e},Some(p)),"relation":kind,"reportedCauseNotIdentifiedCausalEffect":matches!(kind,"reported-explanation"|"reported-consequence")}));if rows.len()>=(if matches!(kind,"nearest-successor"|"nearest-predecessor"){256}else{24}){nearest_scope_truncated=matches!(kind,"nearest-successor"|"nearest-predecessor");break;}}
  }
 }
 // "Next" is nearest among known temporal successors, not every later
 // occurrence. Preserve incomparable candidates; never claim an exhaustive
 // world chronology or resolve inconsistent cyclic source evidence by rank.
 if matches!(kind,"nearest-successor"|"nearest-predecessor")&&!nearest_scope_truncated{
  let original=rows.clone();let mut adjacency=BTreeMap::<&str,Vec<&str>>::new();for edge in &before{adjacency.entry(&edge.a).or_default().push(&edge.b);}let mut reachable=BTreeMap::<String,BTreeSet<String>>::new();for r in &original{let Some(id)=r["relatedOccurrence"]["event"].as_str()else{continue;};if reachable.contains_key(id){continue;}let mut seen=BTreeSet::<String>::new();let mut queue=VecDeque::from([id]);while let Some(node)=queue.pop_front(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: nearest retained event comparison".into());}if !seen.insert(node.into()){continue;}queue.extend(adjacency.get(node).into_iter().flatten().copied());}reachable.insert(id.into(),seen);}
  rows.retain(|row|{let Some(id)=row["relatedOccurrence"]["event"].as_str()else{return true;};let Some(t)=row["target"]["event"].as_str()else{return true;};!original.iter().any(|other|{let Some(other_id)=other["relatedOccurrence"]["event"].as_str()else{return false;};if other_id==id||other["target"]["event"]!=t{return false;}let (first,second)=if kind=="nearest-successor"{(other_id,id)}else{(id,other_id)};reachable.get(first).is_some_and(|v|v.contains(second))&&!reachable.get(second).is_some_and(|v|v.contains(first))})});for row in &mut rows{row["nearestAmongRetainedComparableOccurrences"]=json!(true);row["completeWorldChronologyNotEstablished"]=json!(true);}
 }
 if matches!(kind,"nearest-successor"|"nearest-predecessor"){rows.truncate(24);}
 // A cause participating in a reported group may contribute to the group's
 // outcome without being an individually sufficient cause. Keep hyperedges
 // intact and include exact original source witness, never flatten to pairs.
 if kind=="reported-consequence"{for f in s.knowledge.bases.iter().filter(|f|!f.atom.negative&&f.atom.predicate=="event_reported_group_relation"&&!f.epistemic.conditional()&&f.valid.contains(s.time)).take(256){if cancel.load(Ordering::Acquire)||rows.len()>=24{break;}if f.atom.arguments.first().and_then(Value::as_str)!=Some("event_reported_cause")||s.knowledge.bases.iter().any(|o|o.atom==f.atom.opposite()&&!o.epistemic.conditional()&&o.valid.contains(s.time)){continue;}let Some(causes)=f.atom.arguments.get(1).and_then(Value::as_array)else{continue;};let Some(effects)=f.atom.arguments.get(2).and_then(Value::as_array)else{continue;};if !causes.iter().any(|v|v.as_str().is_some_and(|id|targets.iter().any(|target|target==id)))||causes.iter().chain(effects).any(|v|v.as_str().is_none_or(|id|!ev.contains_key(id))){continue;}rows.push(json!({"reportedGroupConsequence":{"causeGroup":causes.iter().filter_map(Value::as_str).filter_map(|id|ev.get(id)).map(describe).collect::<Vec<_>>(),"effectGroup":effects.iter().filter_map(Value::as_str).filter_map(|id|ev.get(id)).map(describe).collect::<Vec<_>>(),"actualGroupSourceWitness":f,"individualSufficiencyNotEstablished":true,"groupNotFlattenedIntoPairwiseRelations":true}}));}}
 if s.meaning["sourceEventReading"]["originalQuestionOperator"]["generalizationRequested"]==true&&matches!(kind,"successors"|"predecessors"){patterns=event_pattern(&ev,&before,&targets,kind);}
 let describe_text=|v:&Value|{let role=&v["roles"];let subject=role["subject"].as_str().unwrap_or("");let predicate=v["predicate"].as_str().unwrap_or("");let object=role["object"].as_str().unwrap_or("");format!("{subject} {predicate} {object}").trim().to_owned()};
 let mut text:String=if rows.is_empty(){"The retained source record does not establish a matching event relationship.".into()}else if kind=="reported-explanation"{"The source record reports these explanations for the occurrence:".into()}else if kind=="reported-consequence"{"The source record reports these consequences or joint outcomes:".into()}else if nearest_scope_truncated{"The retained temporal candidate set exceeds this bounded comparison, so I cannot establish which occurrence is nearest. These are some supported related occurrences:".into()}else if matches!(kind,"nearest-successor"|"nearest-predecessor"){"Among the comparable occurrences in the retained record, the nearest are:".into()}else{"The retained event record supports these related occurrences or temporal details:".into()};
 for row in &rows{if let Some(v)=row.get("relatedOccurrence"){let body=if let Some(event)=v["event"].as_str(){surface_graph::realize_event(s,event,grant,cancel)?.and_then(|r|r["text"].as_str().map(str::to_owned)).unwrap_or_else(||describe_text(v))}else{describe_text(v)};text.push_str(&format!("\n• {body}"));}else if let Some(group)=row.get("reportedGroupConsequence"){let causes=group["causeGroup"].as_array().into_iter().flatten().map(&describe_text).collect::<Vec<_>>();let effects=group["effectGroup"].as_array().into_iter().flatten().map(&describe_text).collect::<Vec<_>>();text.push_str(&format!("\n• Together, the source attributes {} to {}. It does not establish an individual sufficient cause.",effects.join("; "),causes.join("; ")));}else if let Some(v)=row.get("value"){text.push_str(&format!("\n• Reported time: {v}"));}}
 let ancestry=if kind=="reported-explanation"{event_graph::causal_ancestry(s,&ev,&targets,grant,cancel)?}else{None};
 if let Some((prose,_))=&ancestry{text=prose.clone();}else if matches!(kind,"reported-explanation"|"reported-consequence"){text.push_str("\nThese are attributed relationships, not independently established causal effects.");}
 if !patterns.is_empty(){text.push_str(&format!("\nI found {} recurrent event-role pattern(s) with two independent fit sources and separate held-out source evidence. This supports a provisional generalization, not a universal rule or population frequency.",patterns.len()));}
 s.answers=json!({"status":if rows.is_empty()&&ancestry.is_none(){"unknown"}else{"supported"},"sourceEventReasoning":{"schema":SCHEMA,"reportedExplanationNetwork":ancestry.map(|(_,v)|v),"inquiryKind":kind,"targetEvents":targets,"actualRelatedOccurrences":rows,"sourceDisjointEventPatternHypotheses":patterns,"nearestCandidateScopeTruncated":nearest_scope_truncated,"causalIdentificationEstablished":false,"unknownIsNotFalse":true},"closureComplete":s.knowledge.complete(),"externalEffectsAuthorized":false});s.responses.push(json!({"text":text}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(())
}
pub(super) fn finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 if s.meaning["eventGraphQuery"]==true{return event_graph::finish(s,grant,cancel);}
 if let Some(kind)=s.meaning["eventInquiry"].as_str().map(str::to_owned){return finish_inquiry(s,&kind,grant,cancel);}
 let q=atoms(&s.meaning)?;let [q]=q.as_slice()else{return Err("E_EVENT: event relation query not singular".into());};let [left,right]=q.arguments.as_slice()else{return Err("E_EVENT: event pair missing".into());};let(Some(left),Some(right))=(left.as_str(),right.as_str())else{return Err("E_EVENT: event identity missing".into());};
 let ev=events(s);let(Some(a),Some(b))=(ev.get(left),ev.get(right))else{reject(s,"source-event-revoked",json!({"originalReferencePreserved":true}));return Ok(());};
 let e=edges(s,&ev,&q.predicate,cancel);let transitive=q.predicate=="event_before";let symmetric=matches!(q.predicate.as_str(),"event_overlap"|"event_temporal_association"|"event_reported_contrast");
 let yes=path(&e,left,right,transitive,cancel).or_else(||symmetric.then(||path(&e,right,left,false,cancel)).flatten());
 let contrary=if transitive{path(&e,right,left,true,cancel)}else{None};
 let negative=s.knowledge.bases.iter().filter(|f|f.atom==q.opposite()&&!f.epistemic.conditional()&&f.valid.contains(s.time)).map(|f|json!({"fact":f.id,"sources":f.sources,"atom":f.atom})).collect::<Vec<_>>();
 let status=match(yes.is_some(),contrary.is_some()||!negative.is_empty()){(true,true)=>"inconsistent",(true,false)=>"supported",(false,true)=>"refuted",_=>"unknown"};
 let support=path_receipt(&e,yes);let opposite=path_receipt(&e,contrary);
 let text=match(q.predicate.as_str(),status){
  ("event_before","supported")=>format!("The retained source evidence places the first described event before the second{}.",if support["strictTransitiveComposition"]==true{" through a chain of individually sourced precedence relations"}else{""}),
  ("event_before","refuted")=>"The retained source evidence places the events in the opposite order, or explicitly contradicts the requested order.".into(),
  ("event_before","inconsistent")=>"The retained ordering evidence is inconsistent: both orders, or a contrary source claim, are supported. I cannot establish one chronology.".into(),
  ("event_reported_cause","supported")=>"The original source reports the first event as an explanation for the second. That is an attributed causal claim, not an independently identified causal effect.".into(),
  (_,"supported")=>"The described event relationship is supported by original attributed source evidence.".into(),
  (_,"refuted")=>"The requested event relationship has explicit contrary evidence.".into(),
  (_,"inconsistent")=>"The source event relationship has conflicting evidence.".into(),
  _=>"The retained evidence does not establish that relationship between the two occurrences. Mention order and missing evidence cannot establish chronology or cause.".into(),
 };
 s.answers=json!({"status":status,"sourceEventReasoning":{"schema":SCHEMA,"originalQuery":q,"leftEvent":describe(a),"rightEvent":describe(b),"supportPath":support,"contraryPath":opposite,"explicitContraryEvidence":negative,"causalIdentificationEstablished":false,"actualSourceRulesOnly":true,"unknownIsNotFalse":true},"closureComplete":s.knowledge.complete(),"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":text}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"semantic.source-event-reasoning",e.len().max(1)as u64,Some(status=="supported"||status=="refuted"),Value::Null);let _=grant;Ok(())
}
pub(super) fn reply(s:&Interaction)->Option<String>{
 if s.meaning["composition"]!=SCHEMA||s.meaning["act"]!="assert"||s.answers["status"]!="supported"||s.answers["closureComplete"]!=true{return None;}
 let relation=s.meaning["sourceEventReading"]["relation"].as_str()?;Some(match relation{"multi-event-source-graph"=>"I retained the connected source events and their distinct temporal and reported causal relationships. Joint explanations remain grouped.","event_before"=>"I retained the two reported occurrences and their explicitly stated order.","event_reported_cause"=>"I retained the reported events and the explanation you attributed to them; that is not an independently established causal effect.",_=>"I retained the two reported occurrences and their stated relationship."}.into())
}
pub(super) fn observe(s:&mut Interaction){
 if s.phase!="done"||s.meaning["composition"]!=SCHEMA&&!s.meaning["openEventFrame"].is_object(){return;}let mut roots=BTreeSet::from([s.source.clone()]);
 if let Some(rows)=s.answers["sourceEventReasoning"]["supportPath"]["sourceRoots"].as_array(){roots.extend(rows.iter().filter_map(Value::as_str).map(str::to_owned));}
 let ev=events(s);for key in ["leftEvent","rightEvent"]{if let Some(r)=s.meaning[key].as_str().and_then(|id|ev.get(id)){roots.extend(r.sources.iter().cloned());}}for id in s.meaning["targetEvents"].as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(r)=ev.get(id){roots.extend(r.sources.iter().cloned());}}
 let mut topical=s.meaning["targetEvents"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|ev.contains_key(*id)).map(str::to_owned).collect::<Vec<_>>();
 for key in ["leftEvent","rightEvent"]{if let Some(id)=s.meaning[key].as_str().filter(|id|ev.contains_key(*id)){if !topical.iter().any(|r|r==id){topical.push(id.into());}}}
 if let Some(id)=s.meaning["openEventFrame"]["event"].as_str().filter(|id|ev.contains_key(*id)){if !topical.iter().any(|r|r==id){topical.push(id.into());}}
 let mut history=s.discourse[FIELD]["occurrenceHistory"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|id|ev.contains_key(*id)).map(str::to_owned).collect::<Vec<_>>();
 for id in &topical{history.retain(|v|v!=id);history.insert(0,id.clone());}history.truncate(24);
 for id in &history{if let Some(e)=ev.get(id){roots.extend(e.sources.iter().cloned());}}
 let left=topical.first().or_else(||history.get(1));let right=topical.get(1).or_else(||history.iter().find(|id|Some(*id)!=left));s.discourse[FIELD]=json!({"schema":SCHEMA,"source":s.source,"leftEvent":left,"rightEvent":right,"currentEventScope":topical,"occurrenceHistory":history,"sourceRoots":roots,"originalSourceEventReading":s.meaning["sourceEventReading"],"mentionOrderNotChronology":true,"worldFactsAssertedByFocus":false});
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{s.discourse[FIELD]["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{if roots(s).is_disjoint(removed){s.discourse[FIELD].clone()}else{Value::Null}}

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
 for row in lexical_clauses(s,model,graph,rank,memory,cancel)?{
  let left=match_events(&ev,&row["left"]);let right=match_events(&ev,&row["right"]);let mut atoms=vec![];let mut unresolved=vec![];
  if let ([a],[b])=(left.as_slice(),right.as_slice()){if let Some(pred)=row["relation"].as_str(){atoms.push(edge_atom(pred,a,b));}}
  else{unresolved.push(json!({"leftCandidateOccurrences":left,"rightCandidateOccurrences":right,"occurrenceIdentityNotAssumed":true}));}
  out.push(json!({"actualEventRelationAtoms":atoms,"actualUnresolvedEventDescriptions":unresolved,"originalSourceEventReading":row,"causalIdentificationEstablished":false}));
 }
 Ok(out)
}
pub(super) fn composed_relation_proof(s:&Interaction,a:&Atom,cancel:&AtomicBool)->Result<Value,String>{
 let ev=events(s);let [left,right]=a.arguments.as_slice()else{return Ok(json!({"status":"unknown"}));};
 let(Some(left),Some(right))=(left.as_str(),right.as_str())else{return Ok(json!({"status":"unknown"}));};
 if !ev.contains_key(left)||!ev.contains_key(right){return Ok(json!({"status":"unknown","eventOccurrenceMissing":true}));}
 let e=edges(s,&ev,&a.predicate,cancel);let strict=a.predicate=="event_before";let symmetric=matches!(a.predicate.as_str(),"event_overlap"|"event_temporal_association"|"event_reported_contrast");
 let yes=path(&e,left,right,strict,cancel).or_else(||symmetric.then(||path(&e,right,left,false,cancel)).flatten());
 let no=if strict{path(&e,right,left,true,cancel)}else{None};
 let neg=s.knowledge.bases.iter().any(|f|f.atom==a.opposite()&&!f.epistemic.conditional()&&f.valid.contains(s.time));
 let status=match(yes.is_some(),no.is_some()||neg){(true,true)=>"inconsistent",(true,false)=>"supported",(false,true)=>"refuted",_=>"unknown"};
 Ok(json!({"status":status,"originalRelation":a,"actualSupportPath":path_receipt(&e,yes),"actualContraryPath":path_receipt(&e,no),"explicitContraryEvidence":neg,"onlyStrictPrecedenceTransitive":strict,"causalIdentificationEstablished":false}))
}
