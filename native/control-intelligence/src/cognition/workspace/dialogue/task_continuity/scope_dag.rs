//! A retained task is a source-authored expression DAG, not a bag of its
//! atomic predicates. Evaluate evidence once per distinct expression,
//! retaining the operators and exact source scope instead of confusing a
//! changed constituent, a changed requirement, and objective fulfillment.
use super::*;
use crate::cognition::semantic::meaning_graph::{Admission,Expression,MeaningGraph,Qualification,ScopeMode,SpeechForce,TruthSupport};
const SCHEMA:&str="asterion.control.original-task-scope-dag/1";

pub(super) fn acquire(s:&Interaction,g:&MeaningGraph,roots:&[String],grant:&Value,c:&AtomicBool)->Result<Value,String>{
 let mut nodes=BTreeMap::<String,Value>::new();let mut visiting=BTreeSet::new();let mut order=vec![];let mut pending=vec![];let mut dependencies=BTreeSet::new();let mut size=0u64;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8;
 let roots=roots.iter().filter(|id|!g.alternatives.iter().any(|a|a.expression.as_str()==id.as_str()&&a.admission==Admission::CompetingCompleteReading)||g.alternatives.iter().any(|a|a.expression.as_str()==id.as_str()&&a.admission==Admission::IndependentlyAdmitted)).cloned().collect::<Vec<_>>();
 for id in roots.iter().rev(){pending.push((id.clone(),false));}
 while let Some((id,exit))=pending.pop(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: retaining task scope graph".into());}
  if nodes.contains_key(&id){continue;}let Some(n)=g.expressions.get(&id)else{return Err("E_INTEGRITY: original task semantic expression missing".into());};
  if !exit{if !visiting.insert(id.clone()){return Err("E_INTEGRITY: cyclic original task scope".into());}pending.push((id.clone(),true));for child in n.expression.children().into_iter().rev(){if !nodes.contains_key(child){pending.push((child.into(),false));}}continue;}
  visiting.remove(&id);let pins=n.source_pins.iter().filter_map(|p|g.sources.get(p).map(|w|json!({"pin":p,"sourceRoot":w.root,"sourcePin":w}))).collect::<Vec<_>>();dependencies.extend(pins.iter().filter_map(|p|p["sourceRoot"].as_str().map(str::to_owned)));
  let row=json!({"originalExpression":n.expression,"originalScope":n.scope,"originalQualification":n.qualification,"sourcePins":pins,"actualAdmissibleReading":!matches!(n.qualification,Qualification::CompetingInterpretation|Qualification::Unresolved)&&n.scope.mode!=ScopeMode::Unresolved});
  size=size.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(4)).saturating_add(id.len()as u64*4+128);if size>memory{return Err("E_RESOURCE: original task scope graph allocation".into());}
  order.push(id.clone());nodes.insert(id,row);
 }
 if roots.is_empty(){return Ok(Value::Null);}
 let body=json!({"schema":SCHEMA,"originalSource":s.source,"originalSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"projectIdentity":super::super::super::meaning_context::project_identity(s),"sourceRoots":dependencies,"roots":roots,"nodes":nodes,"postorder":order,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 Ok(json!({"digest":digest("control.original-task-scope-dag",&body)?,"body":body}))
}
#[derive(Clone,Copy,Default)]
struct State{support:TruthSupport,settled:bool}
fn read(value:&Value)->State{State{support:TruthSupport::from_status(&value["status"]),settled:value["actualCompleteEvidenceAssessment"]==true}}
fn condition_state(cond:&Value,pending:&Value,atom:&Atom)->Option<(State,String)>{
 let id=cond["actualOriginalConditionIdentity"].as_str()?;if pending.get(id).is_some(){return Some((State::default(),id.into()));}
 let original=decode::<Atom>(&cond["atom"],"original scope constituent").ok()?;let polarity=if original==*atom{false}else if original.opposite()==*atom{true}else{return None;};
 let proof=&cond["lastActualProof"];if proof["closureComplete"]!=true||proof["status"]!=cond["lastActualStatus"]{return Some((State::default(),id.into()));}
 let mut support=TruthSupport::from_status(&proof["status"]);if polarity{support=support.negate();}
 Some((State{support,settled:true},id.into()))
}
fn combine(children:&[State],all:bool)->State{State{support:TruthSupport::combine(&children.iter().map(|c|c.support).collect::<Vec<_>>(),all),settled:!children.is_empty()&&children.iter().all(|c|c.settled)}}
fn state_of(values:&BTreeMap<String,Value>,id:&str)->State{values.get(id).map(read).unwrap_or_default()}
fn child_row(values:&BTreeMap<String,Value>,id:&str)->Value{let state=state_of(values,id);json!({"expressionId":id,"status":state.support.status(),"actualCompleteEvidenceAssessment":state.settled})}

/// The immutable original DAG is independently sealed with source identity.
/// Actual terminal task and intent review both use the same local operator
/// semantics. Even a completely supported requirement is not execution.
pub(in crate::cognition::workspace::dialogue) fn evaluate(dag:&Value,source:&Value,sha:&Value,conditions:&[Value],pending:&Value)->Result<Value,String>{
 if dag.is_null(){return Ok(Value::Null);}
 let body=&dag["body"];if body["schema"]!=SCHEMA||body["originalSource"]!=*source||body["originalSourceSha256"]!=*sha||body["externalEffectsAuthorized"]!=false||dag["digest"]!=digest("control.original-task-scope-dag",body)?{return Err("E_INTEGRITY: retained original task scope identity changed".into());}
 let nodes=body["nodes"].as_object().ok_or("E_SCOPE: original task scope nodes")?;let order=body["postorder"].as_array().ok_or("E_SCOPE: original task scope order")?;
 if order.len()!=nodes.len(){return Err("E_INTEGRITY: original task scope order extent".into());}
 let mut leaves=BTreeMap::<String,Vec<&Value>>::new();for row in conditions{if let Some(id)=row["originalSourceEvidence"]["actualOriginalExpressionId"].as_str(){leaves.entry(id.into()).or_default().push(row);}}
 let mut values=BTreeMap::<String,Value>::new();
 for id in order{let id=id.as_str().ok_or("E_SCOPE: original task expression identity")?;if values.contains_key(id){return Err("E_INTEGRITY: duplicate original task expression".into());}let n=nodes.get(id).ok_or("E_INTEGRITY: original task expression removed")?;let expression=decode::<Expression>(&n["originalExpression"],"original task scoped expression")?;let child_ids=expression.children();if child_ids.iter().any(|id|!values.contains_key(*id)){return Err("E_INTEGRITY: original task scope child ordering".into());}
  let mut details=Value::Null;let mut state=State::default();let kind;
  if n["actualAdmissibleReading"]!=true{kind="unresolved-reading";}else{match &expression{
   Expression::Atom{atom,..}=>{kind="ground-constituent";let available=leaves.get(id).into_iter().flatten().filter_map(|r|condition_state(r,pending,atom)).collect::<Vec<_>>();let qualified=available.iter().filter(|(s,_)|s.settled).map(|(s,_)|*s).collect::<Vec<_>>();if let Some(first)=qualified.first(){if qualified.iter().all(|s|s.support==first.support){state=*first;}}details=json!({"actualOriginalGroundConditionIdentities":available.iter().map(|(_,i)|i).collect::<Vec<_>>(),"actualSourceGroundAtom":atom,"factualAssessmentOfContentOnly":true});},
   Expression::All{children}|Expression::Any{children}=>{let all=matches!(&expression,Expression::All{..});kind=if all{"conjunction"}else{"disjunction"};state=combine(&children.iter().map(|v|state_of(&values,v)).collect::<Vec<_>>(),all);},
   Expression::Not{child}=>{kind="negation";state=state_of(&values,child);state.support=state.support.negate();},
   Expression::Goal{desired,conditions,constraints}=>{kind="goal";details=json!({"desiredOutcomeEvidence":child_row(&values,desired),"prerequisiteEvidence":conditions.iter().map(|x|child_row(&values,x)).collect::<Vec<_>>(),"constraintEvidence":constraints.iter().map(|x|child_row(&values,x)).collect::<Vec<_>>(),"actualGoalExecutionEstablished":false});},
   Expression::Speech{force,content,..}=>{kind="original-speech-scope";if matches!(force,SpeechForce::Assert|SpeechForce::Correct|SpeechForce::Goal|SpeechForce::Plan|SpeechForce::Other){state=state_of(&values,content);}details=json!({"originalSpeechForce":force,"contentEvidence":child_row(&values,content),"speechForceNotFactualEvidence":true});},
   Expression::Conditional{guard,consequence,necessary_only,..}=>{kind="conditional";let guard_state=state_of(&values,guard);let disposition=if *necessary_only{"necessary-relation-not-an-activation-trigger"}else if !guard_state.settled{"guard-assessment-pending"}else{match guard_state.support.status(){"supported"=>"guard-supported","refuted"=>"guard-refuted","inconsistent"=>"guard-conflicting",_=>"guard-unestablished"}};
    details=json!({"guardEvidence":child_row(&values,guard),"consequenceEvidence":child_row(&values,consequence),"actualCurrentApplicability":disposition,"necessaryOnly":necessary_only,"materialImplicationNotAssumed":true,"conditionalLawEstablished":false});},
   Expression::Attributed{content,..}=>{kind="attributed";details=json!({"contentEvidence":child_row(&values,content),"sourceAttributionNotFactualTruth":true});},
   Expression::Modal{content,condition,forces,..}=>{kind="modal";details=json!({"originalModalForces":forces,"contentEvidence":child_row(&values,content),"conditioningEvidence":condition.as_ref().map(|x|child_row(&values,x)),"permissionOrNecessityNotEstablishedByContent":true});},
   // These operators need their native relational or branch evaluators.
   // Current factual results on their constituents do not establish them.
   Expression::Hypothetical{..}=>{kind="hypothetical";},Expression::Quantified{..}=>{kind="quantified";},Expression::Temporal{..}=>{kind="temporal";},Expression::Causal{..}=>{kind="causal";},_=>{kind="unresolved-native-operator";}
  }}
  if n["originalScope"]["mode"]=="hypothetical"||n["originalScope"]["mode"]=="reported"||n["originalScope"]["mode"]=="source-attributed"{details=json!({"operatorDetails":details,"actualContentEvidenceStatus":state.support.status(),"actualContentEvidenceComplete":state.settled,"actualNonFactualOriginalScopePreserved":true});state=State::default();}
  values.insert(id.into(),json!({"kind":kind,"status":state.support.status(),"actualCompleteEvidenceAssessment":state.settled,"actualChildExpressionIds":child_ids,"details":details}));
 }
 let roots=body["roots"].as_array().ok_or("E_SCOPE: original task scope roots")?;if roots.iter().any(|id|id.as_str().is_none_or(|x|!values.contains_key(x))){return Err("E_INTEGRITY: missing original task root".into());}
 let root_rows=roots.iter().filter_map(Value::as_str).map(|id|child_row(&values,id)).collect::<Vec<_>>();
 Ok(json!({"schema":"asterion.control.task-scope-evidence/1","actualOriginalScopeDigest":dag["digest"],"actualRoots":root_rows,"actualExpressionAssessments":values,"actualOriginalTaskScopesPreserved":true,"actualWholeObjectiveFulfillmentEstablished":false,"externalEffectsAuthorized":false}))
}
/// Compare meaning, not time stamps or proof receipts: a newly supported
/// alternative, changed applicability, or broader conjunction now produces
/// an explicit reassessment even when its sibling statuses are unchanged.
pub(super) fn changes(before:&Value,after:&Value)->Vec<Value>{
 let mut out=vec![];let Some(rows)=after["actualExpressionAssessments"].as_object()else{return out;};for(id,row)in rows{let old=&before["actualExpressionAssessments"][id];if old.is_null()||old==row||row["kind"]=="ground-constituent"{continue;}out.push(json!({"actualOriginalExpressionId":id,"kind":row["kind"],"previous":old,"current":row,"originalRequirementModified":false}));}out
}
/// Actual scope dispositions, localized separately from their original
/// source expression. The expression identity remains available to a UI;
/// don't express an unestablished counterfactual as an observed condition.
pub(in crate::cognition::workspace::dialogue) fn describe_change(lang:&str,change:&Value)->String{
 let current=&change["current"];let status=current["status"].as_str().unwrap_or("unknown");let kind=change["kind"].as_str().unwrap_or("");
 if kind=="conditional"{let disposition=current["details"]["actualCurrentApplicability"].as_str().unwrap_or("");return match(lang,disposition){
  ("fr","guard-supported")=>"Les éléments actuels étayent le déclencheur d’une obligation conditionnelle.",("de","guard-supported")=>"Die aktuellen Belege stützen den Auslöser einer bedingten Anforderung.",("ja","guard-supported")=>"条件付き要件の発動条件に現在の根拠があります。",(_,"guard-supported")=>"Current evidence supports the trigger of a conditional requirement.",
  ("fr","guard-refuted")=>"Le déclencheur d’une obligation conditionnelle est désormais contredit.",("de","guard-refuted")=>"Der Auslöser einer bedingten Anforderung ist nun widerlegt.",("ja","guard-refuted")=>"条件付き要件の発動条件に反証があります。",(_,"guard-refuted")=>"Current evidence contradicts the trigger of a conditional requirement.",
  ("fr","guard-conflicting")=>"Les éléments concernant un déclencheur conditionnel se contredisent.",("de","guard-conflicting")=>"Die Belege für einen bedingten Auslöser widersprechen sich.",("ja","guard-conflicting")=>"条件付きの発動条件について根拠が矛盾しています。",(_,"guard-conflicting")=>"Evidence about a conditional trigger conflicts.",
  ("fr","guard-unestablished"|"guard-assessment-pending")=>"Un déclencheur conditionnel doit encore être établi.",("de","guard-unestablished"|"guard-assessment-pending")=>"Ein bedingter Auslöser muss noch belegt werden.",("ja","guard-unestablished"|"guard-assessment-pending")=>"条件付きの発動条件はまだ確定していません。",(_,"guard-unestablished"|"guard-assessment-pending")=>"A conditional trigger remains unestablished.",_=>""}.into();}
 if !matches!(kind,"conjunction"|"disjunction"|"negation"){return String::new();}
 let label=match(lang,kind){("fr","conjunction")=>"L’ensemble des conditions conjointes",("fr","disjunction")=>"L’alternative de conditions",("fr",_)=>"La condition négative composée",("de","conjunction")=>"Die gemeinsamen Bedingungen",("de","disjunction")=>"Die alternativen Bedingungen",("de",_)=>"Die verneinte zusammengesetzte Bedingung",("ja","conjunction")=>"連言条件",("ja","disjunction")=>"選択条件",("ja",_)=>"否定された複合条件",(_,"conjunction")=>"The combined conditions",(_,"disjunction")=>"The alternative conditions",_=>"The composite negated condition"};
 let disposition=match(lang,status){("fr","supported")=>"sont étayées",("fr","refuted")=>"sont contredites",("fr","inconsistent")=>"ont des preuves contradictoires",("fr",_)=>"ne sont pas établies",("de","supported")=>"sind belegt",("de","refuted")=>"sind widerlegt",("de","inconsistent")=>"haben widersprüchliche Belege",("de",_)=>"sind nicht belegt",("ja","supported")=>"が支持されています",("ja","refuted")=>"に反証があります",("ja","inconsistent")=>"に根拠の矛盾があります",("ja",_)=>"は未確定です",(_,"supported")=>"are supported",(_,"refuted")=>"are contradicted",(_,"inconsistent")=>"have conflicting evidence",_=>"are not established"};
 let incomplete=if current["actualCompleteEvidenceAssessment"]==true{""}else{match lang{"fr"=>" (examen des éléments encore incomplet)","de"=>" (Belegprüfung noch nicht vollständig)","ja"=>"（根拠の確認は未完了）",_=>" (evidence review is still incomplete)"}};format!("{label} {disposition}{incomplete}.")
}
