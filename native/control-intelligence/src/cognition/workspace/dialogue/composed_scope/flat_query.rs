//! Shared exact native flat-query proof over retained scoped conditions.
//! The query's own projection, variables, exclusion and original semantic
//! reading are preserved. No scoped rule becomes a global observation.
use super::*;
const SCHEMA:&str="asterion.control.original-flat-source-condition-proof/1";
#[derive(Clone,Serialize,Deserialize)]
struct Cursor{schema:String,binding:String,descriptor:Value,incumbent:Value,checkpoint:Value,#[serde(default)]answer:Value,work:u64}
fn bind(s:&Interaction,q:&Value)->Result<String,String>{digest("control.exact-flat-source-condition-query",&json!([s.source,s.source_text_origin_offset,asterion_store::persistence::hash(s.text.as_bytes()),super::super::super::meaning_context::project_identity(s),s.time,s.knowledge.revision,super::super::discourse_purpose::proof_context_pin(s)?,q]))}
pub(super) fn relevant(s:&Interaction,q:&Value)->bool{
 if q["exactNativeQueryScopeVerified"]!=true||!super::super::discourse_purpose::original_query_references_live(s,q){return false;}
 let Ok(atoms)=decode::<Vec<Atom>>(&q["atoms"],"exact local source query scope")else{return false;};
 !atoms.is_empty()&&atoms.iter().all(|a|a.predicate!="source_scoped_predication"&&a.validate(false).is_ok())&&atoms.iter().any(|a|source_rules::relevant_for(s,a))
}
pub(super) fn evaluate(s:&Interaction,q:&Value,checkpoint:Option<&Value>,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 if !relevant(s,q){return Ok(None);}
 let atoms=decode::<Vec<Atom>>(&q["atoms"],"original independently admitted flat query")?;
 let v=contextual_quantifier::advance_query(s,&atoms,q["act"].as_str().ok_or("E_SCOPE: original flat query act")?,q.get("excludedBinding").filter(|v|!v.is_null()),checkpoint,grant,c)?;
 Ok(Some(v))
}
pub(super) fn active(s:&Interaction)->bool{s.pending.as_ref().is_some_and(|p|p["schema"]==SCHEMA)}
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if read_only_context(&s.meaning)||s.answers["reviewedSourceQuery"].is_object()||s.answers["actualReadOnlyLocalSourceQueryProof"].is_object(){return Ok(false);}
 let Some(descriptor)=super::super::discourse_purpose::exact_query_descriptor(&s.meaning,&s.answers)else{return Ok(false);};if !relevant(s,&descriptor){return Ok(false);}
 let cursor=Cursor{schema:SCHEMA.into(),binding:bind(s,&descriptor)?,descriptor,incumbent:s.answers.clone(),checkpoint:Value::Null,answer:Value::Null,work:0};
 s.pending=Some(json!(cursor));s.phase="source-composed-proof".into();s.blocker=Value::Null;
 advance(s,grant,c)?;Ok(true)
}
fn pause(s:&mut Interaction,p:&Cursor,blocker:Value){s.answers=json!({"status":"source-contextual-native-query-pending","actualOriginalQueryScope":p.descriptor,"actualIncumbentNativeQueryProofRetained":true,"actualOriginalQueryMeaningRetained":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});s.pending=Some(json!(p));s.blocker=blocker;}
fn pending_gap(s:&mut Interaction,p:&Cursor,detail:&Value){
 // A genuinely blocked source-rule search is not an authoritative new
 // result. Preserve the incumbent proof's epistemic status separately,
 // and expose the unresolved original scope rather than declare success.
 s.answers=p.incumbent.clone();s.answers["actualIncumbentNativeQueryStatus"]=p.incumbent["status"].clone();s.answers["status"]=json!("unknown");s.answers["closureComplete"]=json!(false);s.answers["actualUnresolvedLocalSourceConditionProof"]=detail.clone();s.answers["actualOriginalNativeQueryScope"]=p.descriptor.clone();s.answers["actualIncumbentProofNotCompleteForExpandedScope"]=json!(true);
 let text=match s.language.as_str(){"fr"=>"J’ai une réponse partielle issue des preuves déjà établies, mais je n’ai pas encore pu vérifier les conditions pertinentes pour cette question.","de"=>"Die bisherigen Belege ergeben eine Teilantwort; die relevanten Bedingungen konnte ich noch nicht vollständig prüfen.","ja"=>"確認済みの証拠から部分的な答えがありますが、関連する条件の検証はまだ完了していません。",_=>"I have a partial answer from the established evidence, but I have not yet verified the relevant conditions for the whole question."};
 s.responses.push(json!({"text":text,"basis":"source-condition-query-unresolved"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<(),String>{
 let mut p=decode::<Cursor>(s.pending.as_ref().ok_or("E_CONTINUATION: missing exact native flat source cursor")?,"original flat source condition cursor")?;
 if p.schema!=SCHEMA||p.binding!=bind(s,&p.descriptor)?||super::super::discourse_purpose::exact_query_descriptor(&s.meaning,&p.incumbent).as_ref()!=Some(&p.descriptor){return Err("E_INTEGRITY: original native flat source condition scope changed".into());}
 let maximum=grant["work"].as_u64().unwrap_or(0);let mut remaining=maximum;
 if p.answer.is_null(){
  let result=match evaluate(s,&p.descriptor,p.checkpoint.is_object().then_some(&p.checkpoint),grant,c){Ok(Some(v))=>v,Ok(None)=>{pending_gap(s,&p,&json!({"actualRetainedSourceConditionalScopeUnavailable":true}));return Ok(());},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{pause(s,&p,json!({"kind":if e.starts_with("E_CANCELLED"){"interrupted"}else{"native-query-resource"},"detail":e}));return Ok(());},Err(e)=>return Err(e)};
  let used=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);remaining=remaining.saturating_sub(used);p.work=p.work.saturating_add(used);experience(s,"semantic.native-flat-source-conditional-query",used,None,Value::Null);
  if result["complete"]!=true{p.checkpoint=result["checkpoint"].clone();pause(s,&p,if result["blocker"].is_null(){json!({"kind":"renewable-work-grant"})}else{result["blocker"].clone()});return Ok(());}
  if result["answer"]["closureComplete"]!=true{pending_gap(s,&p,&result);return Ok(());}p.answer=result["answer"].clone();p.checkpoint=Value::Null;
 }
 if remaining==0||c.load(Ordering::Acquire){pause(s,&p,json!({"kind":if c.load(Ordering::Acquire){"interrupted"}else{"renewable-work-grant"},"actualNativeProofCompleteSurfacePending":true}));return Ok(());}
 let mut local=grant.clone();let proof_grant=remaining/3;local["work"]=json!(remaining.saturating_sub(proof_grant));
 let (mut text,mut surface_receipt)=super::super::discourse_purpose::current_native_query_surface(s,&p.descriptor,&p.answer,&local,c)?;
 let mut notes=vec![];let mut proof_budget=proof_grant;let mut proof_local=grant.clone();proof_local["work"]=json!(proof_grant);owner_rule_explanations(s,&p.answer,&proof_local,c,&mut notes,&mut proof_budget)?;experience(s,"language.native-source-condition-proof-realization",proof_grant.saturating_sub(proof_budget),None,Value::Null);
 if !notes.is_empty(){text.push('\n');text.push_str(&notes.join(" "));surface_receipt["actualWitnessedSourceConditionsRealized"]=json!(notes);}
 let mut current=p.answer;current["actualNativeOriginalFlatQueryMeaningPreserved"]=json!(true);current["actualIndependentIncumbentNativeQueryProof"]=p.incumbent;current["actualSourceScopedNativeQueryRealization"]=surface_receipt;current["actualSourceScopedQueryNoGlobalFactMutation"]=json!(true);
 s.answers=current;s.responses.push(json!({"text":text,"basis":"exact-native-original-query-over-source-conditions"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(())
}
