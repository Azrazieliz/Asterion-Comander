//! Lower original quantified relational requirements to the generic finite
//! search compiler's domain/constraint/objective expressions. These are
//! mathematical source clauses, not copied assignment implementation files.
//! The search algorithm itself is independently composed in native IR.
use super::*;
use super::super::super::finite_domain_program_synthesis as ir;
use ir::{c as val,v,g,at,len,int,cmp,and,iff,arr,rec,call,range,fold,map,filter,bind,ConstraintSpec};
fn input(name:&str)->Value{json!({"op":"input","path":format!("/{}",name.replace('~',"~0").replace('/',"~1"))})}
fn field(row:Value,name:&str)->Value{g(row,&format!("/{}",name.replace('~',"~0").replace('/',"~1")))}
fn required(v:&Value,key:&str)->Result<String,String>{nonempty(v,key)}
fn signed_score(rule:&Value,left:Value,right:Value)->Result<Value,String>{
 let name=required(rule,"field")?;let raw=field(left,&name);
 let value=if rule["pairDependent"]==true{at(raw,field(right,"id"))}else{raw};
 Ok(if rule["direction"]=="min"{int("sub",val(json!(0)),value)}else{value})
}
pub(super) fn synthesize(q:&Value,objective:&str,obligations:&Value,contract:&Value,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: original quantified constraint IR".into());}
 let left_name=required(contract,"leftEntity")?;let right_name=required(contract,"rightEntity")?;
 let left=input(&left_name);let right=input(&right_name);let n=len(left.clone());let m=len(right.clone());let prefix=v("prefix");let index=int("sub",len(prefix.clone()),val(json!(1)));let chosen=at(prefix.clone(),index.clone());
 let mut guards=vec![];
 for rule in contract["subsetConstraints"].as_array().into_iter().flatten(){
   let a=field(at(left.clone(),index.clone()),&required(rule,"requiredField")?);let z=field(at(right.clone(),chosen.clone()),&required(rule,"availableField")?);
   guards.push(fold(a,val(json!(true)),"required_element","subset_so_far",and(vec![v("subset_so_far"),cmp("in",v("required_element"),z)])));
 }
 for rule in contract["capacityConstraints"].as_array().into_iter().flatten(){
   let field_name=required(rule,"demandField")?;let capacity=field(at(right.clone(),chosen.clone()),&required(rule,"capacityField")?);
   let usage=fold(range(val(json!(0)),len(prefix.clone())),val(json!(0)),"assigned_position","usage",iff(cmp("eq",at(prefix.clone(),v("assigned_position")),chosen.clone()),int("add",v("usage"),field(at(left.clone(),v("assigned_position")),&field_name)),v("usage")));
   guards.push(cmp("le",usage,capacity));
 }
 let admit=iff(cmp("eq",chosen.clone(),m.clone()),val(json!(true)),and(guards));
 let objectives=contract["lexicographicObjectives"].as_array().filter(|x|!x.is_empty()).ok_or("E_SCOPE: original typed objective vector")?;
 let mut scores=vec![];let mut bounds=vec![];
 for (dim,rule) in objectives.iter().enumerate(){
   let slot=format!("objective_index_{dim}");let total=format!("objective_total_{dim}");let target=at(prefix.clone(),v(&slot));
   let value=signed_score(rule,at(left.clone(),v(&slot)),at(right.clone(),target.clone()))?;
   let score=fold(range(val(json!(0)),len(prefix.clone())),val(json!(0)),&slot,&total,iff(cmp("eq",target,m.clone()),v(&total),int("add",v(&total),value)));
   scores.push(score.clone());
   // A dimension-wise optimistic bound independently ignores all remaining
   // shared constraints and allows unassignment (zero). Every feasible
   // completion's signed objective vector is lexicographically <= this.
   let future=format!("remaining_variable_{dim}");let remaining_total=format!("remaining_bound_{dim}");let target_slot=format!("possible_target_{dim}");let row_best=format!("row_bound_{dim}");
   let value=signed_score(rule,at(left.clone(),v(&future)),at(right.clone(),v(&target_slot)))?;
   let best=fold(range(val(json!(0)),m.clone()),val(json!(0)),&target_slot,&row_best,bind(vec![("prospective_value",value)],iff(cmp("gt",v("prospective_value"),v(&row_best)),v("prospective_value"),v(&row_best))));
   let upper=fold(range(len(prefix.clone()),n.clone()),score,&future,&remaining_total,int("add",v(&remaining_total),best));bounds.push(upper);
 }
 let priority=signed_score(&objectives[0],at(left.clone(),len(prefix.clone())),at(right.clone(),v("item")))?;
 // Objective-derived ordering: explore greater signed first-dimension
 // contributions first (stack pops the last), with unassigned at zero.
 let domain=json!({"op":"sort","order":"numeric","value":range(val(json!(0)),int("add",m.clone(),val(json!(1)))),"key":iff(cmp("eq",v("item"),m.clone()),val(json!(0)),priority)});
 let spec=ConstraintSpec{domain,admit,complete:cmp("eq",len(prefix.clone()),n.clone()),score:arr(scores),bound:Some(arr(bounds)),prefix:arr(vec![]),extra:BTreeMap::new()};
 let max=q["grant"]["maxAssignments"].as_u64().unwrap_or(32768).clamp(1,65536);let search=ir::compile(spec,max)?;
 let search_state=g(v("result"),"/state");let witness=g(search_state.clone(),"/best");let score=g(search_state.clone(),"/score");let found=g(search_state.clone(),"/found");
 let values=arr(objectives.iter().enumerate().map(|(i,r)|{let value=at(score.clone(),val(json!(i)));if r["direction"]=="min"{int("sub",val(json!(0)),value)}else{value}}).collect());
 let assigned_indices=filter(range(val(json!(0)),len(witness.clone())),"candidate_position","ignored_position",cmp("ne",at(witness.clone(),v("candidate_position")),m.clone()));
 let assignments=map(assigned_indices,"candidate_position",rec(vec![("leftId",field(at(left.clone(),v("candidate_position")),"id")),("rightId",field(at(right.clone(),at(witness.clone(),v("candidate_position"))),"id"))]));
 let unassigned=map(filter(range(val(json!(0)),len(witness.clone())),"unassigned_position","ignored_unassigned_position",cmp("eq",at(witness.clone(),v("unassigned_position")),m)), "unassigned_position",field(at(left.clone(),v("unassigned_position")),"id"));
 let output=bind(vec![("result",search["body"].clone())],rec(vec![
   ("state",iff(and(vec![g(v("result"),"/complete"),found.clone()]),val(json!("optimal")),val(json!("bounded")))),
   ("objectiveValues",iff(found.clone(),values,val(Value::Null))),("assignments",iff(found.clone(),assignments,arr(vec![]))),
   ("unassigned",iff(found.clone(),unassigned,arr(vec![]))),("expanded",g(v("result"),"/iterations")),("optimalityEstablished",and(vec![found,g(v("result"),"/complete")]))
 ]));
 let mut p=search;p["body"]=output;super::super::super::analysis::pure_closed(&p)?;
 let pin=digest("control.original-finite-domain-native-constraint-program",&json!({"contract":contract,"program":p}))?;
 let emitted=super::super::super::source_backends::emit(&json!({"program":p,"language":"python"}))?;
 b.spend(1,1)?;let mut independent=vec![];let mut all=true;
 if let Some(doc)=q.get("independentEvaluationDocument").filter(|d|!d.is_null()){
   let text=nonempty(doc,"text")?;let sha=hash(&text);let root=nonempty(doc,"sourceRoot")?;
   if doc["sha256"]!=sha||q["sourceRoot"]==root||sha==hash(objective){return Err("E_PROVENANCE: separately authored original quantified constraint assessment required".into());}
   let data:Value=serde_json::from_str(&text).map_err(|_|"E_EVIDENCE: original independently authored quantified constraint cases")?;
   if data["schema"]=="asterion.control.independent-ordinary-assignment/1"&&data["originalObjective"]==objective{
     let mut seen=BTreeSet::new();
     for row in data["cases"].as_array().filter(|x|(2..=64).contains(&x.len())).ok_or("E_EVIDENCE: exact original quantified constraint cases")?{
       if !seen.insert(row["input"].to_string()){return Err("E_PROVENANCE: duplicate independent constraint input".into());}
       let oracle=reference(contract,&row["input"],c)?;
       let actual=b.run(&p,&row["input"],c)?["output"].clone();
       let expected=&row["expectedObjectiveValues"];let passed=actual["optimalityEstablished"]==true&&actual["objectiveValues"]==*expected&&oracle["objectiveValues"]==*expected;all&=passed;
       independent.push(json!({"input":row["input"],"actualSynthesizedNativeProgramOutput":actual,"independentOriginalExpectedObjectiveValues":expected,"actualIndependentExhaustiveReference":oracle,"matchedObjectiveValues":passed,"actualIndependentReturnedWitnessQualificationEstablished":false,"actualGeneratedSourceHostExecuted":false}));
     }
   }
 }
 Ok(json!({"schema":"asterion.control.original-finite-domain-synthesized-program/1","state":if all{"native-original-constraint-program-direct-source-proposed-outer-application-unresolved"}else{"native-frozen-constraint-program-failed-independent-objective"},"sourceRoot":nonempty(q,"sourceRoot")?,"originalObjective":objective,"originalObligationContract":obligations,"originalConstraintAlgebra":contract,"actualGeneratedNativeProgram":p,"program":p,"frozenCandidateDigest":pin,"generatedFiles":if all{emitted["generatedFiles"].clone()}else{json!([])},"targetLanguage":"python","actualSourceSearchMechanism":"generic finite-domain IR compiler with original typed domain, prefix constraints, lexicographic score and admissible bound","actualSearchStepBudget":max,"actualIndependentOriginalBehaviorEstablished":false,"actualIndependentNativeObjectiveValuesMatched":all&&independent.len()>=2,"actualIndependentOriginalNativeConstraintCases":independent,"actualIndependentReturnedWitnessQualificationEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"actualHostCompilationEstablished":false,"actualOuterWorkflowAndUserInterfaceSynthesisEstablished":false,"ordinaryApplicationOutputTemplateUsed":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false,"publicationAuthorized":false}))
}
