//! Native source event reasoning over actual admitted clause descriptions.
//! Temporal precedence, overlap, temporal association and reported causal
//! explanations are separately scoped relations. Only strict precedence
//! composes transitively; reported causation is never causal identification.
use super::*;
use std::collections::VecDeque;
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
fn signature(frame:&Value)->Value{let mut role=frame["roles"].as_array().into_iter().flatten().map(|r|json!({"role":r["role"],"value":r["value"]})).collect::<Vec<_>>();role.sort_by_key(Value::to_string);json!({"predicate":frame["predicate"],"roles":role,"grammaticalTense":frame["grammaticalTense"]})}
fn descriptor(row:&Value,graph:&Value,text:&str)->Value{
 let frame=&row["meaning"]["openEventFrame"];let spans=graph["tokens"].as_array().into_iter().flatten().filter_map(|n|{let a=n["byteSpan"][0].as_u64()?as usize;let b=n["byteSpan"][1].as_u64()?as usize;Some(json!({"span":[a,b],"text":text.get(a..b)?}))}).collect::<Vec<_>>();
 json!({"signature":signature(frame),"eventFrame":frame,"sourceTokens":spans,"sourceRoleWitness":row,"propositionDescriptionNotOccurrenceProof":true})
}
fn lexical_clauses(s:&Interaction,model:&control_language_structure::StructureModel,g:&Value,rank:usize,memory:u64,cancel:&AtomicBool)->Result<Vec<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(vec![]);};let Some(main)=nodes.iter().find(|n|n["head"]==0&&pos(n)=="VERB")else{return Ok(vec![]);};let Some(mid)=id(main)else{return Ok(vec![]);};let all=nodes.iter().filter_map(id).collect::<BTreeSet<_>>();
 let mut readings=vec![];
 for sub in children(nodes,mid).filter(|n|rel(n)=="advcl"&&pos(n)=="VERB"){
  let Some(sid)=id(sub)else{continue;};let markers=children(nodes,sid).filter_map(|n|connective(n).map(|r|(n,r))).collect::<Vec<_>>();let [(marker,relation)]=markers.as_slice()else{continue;};let Some(marker_id)=id(marker)else{continue;};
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
fn setup(s:&mut Interaction,reading:Value,ask:bool)->Result<bool,String>{
 let predicate=reading["relation"].as_str().unwrap_or("").to_owned();if predicate.is_empty(){return Ok(false);}
 if ask{
  let event_rows=events(s);let left=match_events(&event_rows,&reading["left"]);let right=match_events(&event_rows,&reading["right"]);
  if left.len()!=1||right.len()!=1{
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
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"sourceEventRelationComposed":true}]);s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();experience(s,"language.source-event-composition",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto")||s.text.len()>4096{return Ok(false);}
 let words=s.text.split(|c:char|!c.is_alphabetic()).map(str::to_ascii_lowercase).collect::<BTreeSet<_>>();if !["before","after","while","when","because","although","though"].iter().any(|w|words.contains(*w)){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;if !graph["tokens"].as_array().into_iter().flatten().any(|n|connective(n).is_some()){return Ok(false);}
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;let mut candidates=BTreeMap::new();
 for(rank,g)in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){for row in lexical_clauses(s,model,g,rank,memory,cancel)?{let key=json!([row["relation"],row["left"]["signature"],row["right"]["signature"]]).to_string();candidates.entry(key).or_insert(row);}}
 if candidates.len()!=1{return Ok(false);}setup(s,candidates.into_values().next().unwrap(),s.text.trim_end().ends_with('?'))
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
  out.push(Edge{a:a.into(),b:b.into(),sources:f.sources.iter().cloned().collect(),fact:json!({"fact":f.id,"atom":f.atom,"sources":f.sources,"kind":"original-attributed-event-relation"})});
 }
 if predicate=="event_before"&&ev.len()<=128{
  // Compare exact independently recorded calendar dates only. No timezone,
  // relative date, duration or clock-time assumption is introduced.
  for a in ev.values(){for b in ev.values(){if a.event==b.event{continue;}let(Some(ad),Some(bd))=(a.roles.get("temporal").and_then(date),b.roles.get("temporal").and_then(date))else{continue;};if ad<bd{let sources=a.sources.union(&b.sources).cloned().collect::<BTreeSet<_>>();out.push(Edge{a:a.event.clone(),b:b.event.clone(),sources:sources.clone(),fact:json!({"kind":"exact-calendar-date-order","earlierDate":ad,"laterDate":bd,"earlierEventWitnesses":a.witnesses,"laterEventWitnesses":b.witnesses,"sources":sources,"timezoneAssumed":false})});}}}
 }out
}
fn path(edges:&[Edge],a:&str,b:&str,transitive:bool,cancel:&AtomicBool)->Option<Vec<usize>>{
 let mut queue=VecDeque::from([(a.to_owned(),Vec::<usize>::new())]);let mut seen=BTreeSet::from([a.to_owned()]);
 while let Some((at,p))=queue.pop_front(){if cancel.load(Ordering::Acquire){return None;}for(i,e)in edges.iter().enumerate().filter(|(_,e)|e.a==at){let mut next=p.clone();next.push(i);if e.b==b{return Some(next);}if transitive&&seen.insert(e.b.clone()){queue.push_back((e.b.clone(),next));}}}None
}
fn describe(e:&Event)->Value{json!({"event":e.event,"predicate":e.predicate,"roles":e.roles,"grammaticalTense":e.tense,"sourceRoots":e.sources,"originalFactIds":e.witnesses})}
fn path_receipt(e:&[Edge],p:Option<Vec<usize>>)->Value{if let Some(p)=p{json!({"steps":p.iter().map(|i|&e[*i].fact).collect::<Vec<_>>(),"sourceRoots":p.iter().flat_map(|i|e[*i].sources.iter().cloned()).collect::<BTreeSet<_>>(),"strictTransitiveComposition":p.len()>1})}else{Value::Null}}
pub(super) fn finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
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
 let relation=s.meaning["sourceEventReading"]["relation"].as_str()?;Some(match relation{"event_before"=>"I retained the two reported occurrences and their explicitly stated order.","event_reported_cause"=>"I retained the reported events and the explanation you attributed to them; that is not an independently established causal effect.",_=>"I retained the two reported occurrences and their stated relationship."}.into())
}
pub(super) fn observe(s:&mut Interaction){
 if s.phase!="done"||s.meaning["composition"]!=SCHEMA{return;}let mut roots=BTreeSet::from([s.source.clone()]);
 if let Some(rows)=s.answers["sourceEventReasoning"]["supportPath"]["sourceRoots"].as_array(){roots.extend(rows.iter().filter_map(Value::as_str).map(str::to_owned));}
 s.discourse[FIELD]=json!({"schema":SCHEMA,"source":s.source,"leftEvent":s.meaning["leftEvent"],"rightEvent":s.meaning["rightEvent"],"sourceRoots":roots,"originalSourceEventReading":s.meaning["sourceEventReading"],"worldFactsAssertedByFocus":false});
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{s.discourse[FIELD]["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{if roots(s).is_disjoint(removed){s.discourse[FIELD].clone()}else{Value::Null}}
