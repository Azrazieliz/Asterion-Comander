//! Evaluate each original desired condition against all relevant current
//! native proof mechanisms. Structured role terms acquired from original
//! prose must not be reduced to unstable display-sensitive fact keys. The
//! isolated role and source-rule proof engines retain independent cursors
//! across renewable work grants. No desired fact is inserted into knowledge.
use super::*;
const FIELD:&str="actualNativeCurrentGoalEvidenceCursor";

fn combined(a:&str,b:&str)->String{
 (if a=="inconsistent"||b=="inconsistent"||a=="supported"&&b=="refuted"||a=="refuted"&&b=="supported"{"inconsistent"}
 else if a=="supported"||b=="supported"{"supported"}else if a=="refuted"||b=="refuted"{"refuted"}else{"unknown"}).into()
}
fn seal(s:&Interaction,goals:&[Atom],cursor:&Value)->Result<String,String>{digest("control.source-goal-evidence-cursor",&json!([s.source,s.knowledge.revision,s.time,goals,cursor]))}
fn retain(s:&mut Interaction,goals:&[Atom],cursor:Value,blocker:Value)->Result<Option<Vec<Value>>,String>{
 let pin=seal(s,goals,&cursor)?;if !s.answers.is_object(){s.answers=json!({});}s.answers[FIELD]=json!({"body":cursor,"digest":pin});s.blocker=blocker;Ok(None)
}
fn proof_resource(s:&mut Interaction,goals:&[Atom],cursor:Value,e:String)->Result<Option<Vec<Value>>,String>{
 if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED"){return retain(s,goals,cursor,json!({"kind":"renewable-native-source-goal-proof","detail":e}));}Err(e)
}

pub(super) fn advance(s:&mut Interaction,goals:&[Atom],grant:&Value,c:&AtomicBool)->Result<Option<Vec<Value>>,String>{
 if let Some(rows)=s.answers["currentGoalEvidence"].as_array(){if rows.len()!=goals.len()||rows.iter().zip(goals).any(|(r,a)|r["goal"]!=json!(a)){return Err("E_INTEGRITY: current native goal criteria changed".into());}return Ok(Some(rows.clone()));}
 let mut cursor=if let Some(body)=s.answers[FIELD].get("body"){if s.answers[FIELD]["digest"]!=seal(s,goals,body)?{return Err("E_INTEGRITY: current native goal source proof cursor changed".into());}body.clone()}else{json!({"position":0,"rows":[],"stage":"exact-and-original-roles","nativeRoleCheckpoint":null,"sourceRuleCheckpoint":null,"proof":null})};
 let pos=cursor["position"].as_u64().unwrap_or(u64::MAX)as usize;if pos>goals.len()||cursor["rows"].as_array().is_none_or(|v|v.len()!=pos){return Err("E_INTEGRITY: source goal proof index changed".into());}
 if pos==goals.len(){let rows=cursor["rows"].as_array().unwrap().clone();s.answers["currentGoalEvidence"]=json!(rows);s.answers.as_object_mut().map(|m|m.remove(FIELD));s.blocker=Value::Null;return Ok(Some(rows));}
 let goal=&goals[pos];if c.load(Ordering::Acquire)||grant["work"].as_u64().unwrap_or(0)==0{return retain(s,goals,cursor,json!({"kind":"renewable-work-grant"}));}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=crate::cognition::workspace::serialized_extent(s)?.saturating_mul(4);if held>=memory{return retain(s,goals,cursor,json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)}));}
 let mut local=grant.clone();local["memoryBytes"]=json!(memory-held);
 if cursor["stage"]=="exact-and-original-roles"{
  let exact=s.knowledge.query(goal,s.time)?;if goal.predicate=="source_scoped_predication"{
   let result=match super::super::scoped_predication::evaluation::branch::advance(s,goal,&[],&[],cursor.get("nativeRoleCheckpoint").filter(|v|!v.is_null()),&local,c){Ok(v)=>v,Err(e)=>return proof_resource(s,goals,cursor,e)};
   let work=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);s.total_work=s.total_work.saturating_add(work);
   if result["complete"]!=true{cursor["nativeRoleCheckpoint"]=result["checkpoint"].clone();return retain(s,goals,cursor,result["blocker"].clone());}
   let mut proof=result["actualScopedBranchProof"].clone();let status=combined(exact["status"].as_str().unwrap_or("unknown"),proof["status"].as_str().unwrap_or("unknown"));proof["status"]=json!(status);proof["closureComplete"]=json!(exact["closureComplete"]==true);proof["actualIndependentExactNativeProof"]=exact;cursor["proof"]=proof;
  }else{cursor["proof"]=exact;s.total_work=s.total_work.saturating_add(1);}
  cursor["stage"]=json!("source-conditional-rule");cursor["nativeRoleCheckpoint"]=Value::Null;return retain(s,goals,cursor,Value::Null);
 }
 if cursor["stage"]=="source-conditional-rule"{
  if goal.predicate=="source_scoped_predication"{
   let res=match super::super::composed_scope::direct_declared_conditional_proof(s,goal,cursor.get("sourceRuleCheckpoint").filter(|v|!v.is_null()),&local,c){Ok(v)=>v,Err(e)=>return proof_resource(s,goals,cursor,e)};
   if let Some(result)=res{let work=result["progress"]["workThisGrant"].as_u64().unwrap_or(0);s.total_work=s.total_work.saturating_add(work);
    if result["complete"]!=true{cursor["sourceRuleCheckpoint"]=result["checkpoint"].clone();return retain(s,goals,cursor,result["blocker"].clone());}
    if let Some(row)=result["actualScopedGroundProofs"].as_array().and_then(|v|v.first()).filter(|r|r["actualIsolatedSourceProof"]["actualOwnerConditionalRuleWitnesses"].as_array().is_some_and(|v|!v.is_empty())){
     let status=combined(cursor["proof"]["status"].as_str().unwrap_or("unknown"),row["actualScopedBranchStatus"].as_str().unwrap_or("unknown"));cursor["proof"]["status"]=json!(status);cursor["proof"]["actualIndependentDeclaredRuleProof"]=result;
    }
   }
  }
  cursor["stage"]=json!("source-realization");cursor["sourceRuleCheckpoint"]=Value::Null;return retain(s,goals,cursor,Value::Null);
 }
 if cursor["stage"]!="source-realization"{return Err("E_INTEGRITY: unknown native source goal proof stage".into());}
 let surface=match realize(s,goal,&local,c){Ok(v)=>v,Err(e)=>return proof_resource(s,goals,cursor,e)};
 let proof=cursor["proof"].clone();cursor["rows"].as_array_mut().unwrap().push(json!({"goal":goal,"proof":proof,"surface":surface,"actualDesiredConditionNotAsserted":true}));
 cursor["position"]=json!(pos+1);cursor["stage"]=json!("exact-and-original-roles");cursor["proof"]=Value::Null;
 s.total_work=s.total_work.saturating_add(1);retain(s,goals,cursor,Value::Null)
}
