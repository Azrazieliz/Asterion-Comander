//! Learn role projection or witness extension of an independently acquired
//! conditional source relation. The original source premises are unchanged;
//! fewer conclusion roles select existing symbolic source terms, and extra
//! roles may expose only variables actually bound by original premises.
//! These remain competing current hypotheses until fresh source assessment.
use super::{hash,R,Atom,Rule,Value,json,variables,AtomicBool,Ordering,BTreeMap,BTreeSet};

const SCHEMA:&str="asterion.control.original-conclusion-role-projection-frontier/1";
fn variable(v:&Value)->bool{v.as_object().is_some_and(|o|o.len()==1&&o.get("var").is_some_and(Value::is_string))}
fn leaves(v:&Value,path:&str,out:&mut Vec<(String,Value)>,depth:u8)->R<()>{
 if depth>64{return Err("E_RESOURCE: original source conclusion term nesting".into());}
 if !variable(v){match v{
  Value::Object(o)if !o.is_empty()=>{for(k,x)in o{leaves(x,&format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),out,depth+1)?;}return Ok(());},
  Value::Array(a)if !a.is_empty()=>{for(i,x)in a.iter().enumerate(){leaves(x,&format!("{path}/{i}"),out,depth+1)?;}return Ok(());},_=>{}
 }}
 out.push((path.to_owned(),v.clone()));Ok(())
}
fn roles(a:&Atom)->R<Vec<(String,Value)>>{let mut result=vec![];for(i,v)in a.arguments.iter().enumerate(){leaves(v,&format!("/{i}"),&mut result,0)?;}Ok(result)}
fn safe_head(rule:&Rule)->bool{
 // Never silently change the arity of a recurring predicate in one
 // source rule while leaving its occurrence in the body unchanged.
 !rule.premises.iter().any(|a|a.predicate==rule.conclusion.predicate&&a.arguments.len()==rule.conclusion.arguments.len())
}
pub(super) fn relevant(rule:&Rule,target:&Atom)->bool{
 safe_head(rule)&&roles(&rule.conclusion).ok().zip(roles(target).ok()).is_some_and(|(a,b)|a.len()!=b.len())
}
struct Basis{source:Vec<(String,Value)>,witnesses:Vec<String>,target_count:usize,projection:bool,count:usize,extent:usize,pin:String}
fn basis(rule:&Rule,target:&Atom)->R<Option<Basis>>{
 if !safe_head(rule){return Ok(None);}
 let source=roles(&rule.conclusion)?;let target_count=roles(target)?.len();if source.len()==target_count{return Ok(None);}
 let projection=target_count<source.len();
 let witnesses=rule.premises.iter().flat_map(|a|variables(&json!(a.arguments))).collect::<BTreeSet<_>>().into_iter()
  // Contextual placeholders represent source-fixed or current binding
  // parameters, not unrestricted additional logical witness variables.
  .filter(|name|!name.starts_with("abstract_constant_")).collect::<Vec<_>>();
 let(count,extent)=if projection{(target_count,source.len())}else{(target_count-source.len(),witnesses.len())};
 if count>0&&extent==0{return Ok(None);}
 let pin=hash(&json!([rule,target,source,witnesses,projection,count,extent]));Ok(Some(Basis{source,witnesses,target_count,projection,count,extent,pin}))
}
fn initial(b:&Basis)->Vec<usize>{if b.projection{(0..b.count).collect()}else{vec![0;b.count]}}
fn valid(indices:&[usize],b:&Basis)->bool{indices.len()==b.count&&indices.iter().all(|i|*i<b.extent)&&indices.windows(2).all(|a|if b.projection{a[0]<a[1]}else{a[0]<=a[1]})}
fn advance(indices:&mut[usize],b:&Basis)->bool{
 for i in (0..indices.len()).rev(){
  let maximum=if b.projection{b.extent.saturating_sub(indices.len()-i)}else{b.extent.saturating_sub(1)};
  if indices[i]<maximum{indices[i]+=1;for j in i+1..indices.len(){indices[j]=if b.projection{indices[j-1]+1}else{indices[i]};}return true;}
 }false
}
fn variant(rule:&Rule,b:&Basis,indices:&[usize])->R<(Rule,Value)>{
 if !valid(indices,b){return Err("E_INTEGRITY: original conclusion role projection cursor changed".into());}
 let mut output=if b.projection{indices.iter().map(|i|b.source[*i].1.clone()).collect::<Vec<_>>()}else{b.source.iter().map(|(_,v)|v.clone()).collect::<Vec<_>>()};
 if !b.projection{output.extend(indices.iter().map(|i|json!({"var":b.witnesses[*i]})));}
 if output.len()!=b.target_count{return Err("E_INTEGRITY: reconstructed logical conclusion role count changed".into());}
 let descriptor=json!({"schema":"asterion.control.source-conclusion-role-projection/1","originalConditionalRuleDigest":hash(&json!(rule)),"actualProjectionOfExistingConclusionRoles":b.projection,"actualPriorConclusionLeafRoleCount":b.source.len(),"actualCurrentLogicalConclusionRoleCount":b.target_count,
  "retainedOriginalConclusionRolePaths":if b.projection{indices.iter().map(|i|b.source[*i].0.clone()).collect::<Vec<_>>()}else{b.source.iter().map(|(p,_)|p.clone()).collect::<Vec<_>>()},
  "additionalOriginalPremiseBoundWitnessVariables":if b.projection{vec![]}else{indices.iter().map(|i|b.witnesses[*i].clone()).collect::<Vec<_>>()},
  "actualOriginalPremisesUnchanged":true,"actualOriginalConclusionPolarityPreserved":true,"causalDirectionOrCurrentWorldTruthEstablished":false,"heldOutcomesUsed":false});
 let mut projected=rule.clone();projected.id=format!("source-conclusion-projection:{}",hash(&descriptor));projected.conclusion.arguments=output;
 Ok((projected,descriptor))
}
/// Exact finite source-role portfolio. Resource grant exhaustion keeps the
/// current transformed source variant and its existing native role cursor.
/// Do not enumerate alternative current outcomes or use held labels here.
pub(super) fn resume(rule:&Rule,facts:&[Atom],target:&Atom,grant:u64,memory:u64,c:&AtomicBool,checkpoint:Option<&Value>)->R<Value>{
 let Some(b)=basis(rule,target)?else{return Ok(json!({"candidateRules":[],"complete":true,"used":0,"actualPendingInputRoleSearchCount":0,"externalEffectsAuthorized":false}));};
 let facts_pin=super::original_relational_input_pin(facts)?;let basis_pin=hash(&json!([b.pin,facts_pin]));
 let mut state=if let Some(cursor)=checkpoint{if cursor["digest"]!=hash(&cursor["body"])||cursor["body"]["schema"]!=SCHEMA||cursor["body"]["actualProjectionInputBasis"]!=basis_pin{return Err("E_REVISION: original source conclusion projection scope changed".into());}cursor["body"].clone()}else{json!({"schema":SCHEMA,"actualProjectionInputBasis":basis_pin,"indices":initial(&b),"variantCursor":null,"variantPrepared":false,"done":false,"candidates":{},"completedVariants":0})};
 let mut used=0u64;let mut blocker=Value::Null;
 while state["done"]!=true&&used<grant{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: current logical role projection".into());}
  let resident=(state.to_string().len()as u64).saturating_mul(4);if resident>=memory{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)});break;}
  let mut indices=serde_json::from_value::<Vec<usize>>(state["indices"].clone()).map_err(|e|e.to_string())?;
  let(transformed,descriptor)=variant(rule,&b,&indices)?;
  if state["variantPrepared"]!=true{used+=1;state["variantPrepared"]=json!(true);if used>=grant{break;}}
  let result=super::propose_same_and_representation_step(&transformed,facts,target,grant-used,memory-resident,c,(!state["variantCursor"].is_null()).then_some(&state["variantCursor"]))?;
  let actual=result["used"].as_u64().unwrap_or(0);if actual>grant-used{return Err("E_RESOURCE: native conclusion projection exceeded grant".into());}used+=actual;
  let candidates=state["candidates"].as_object_mut().ok_or("E_INTEGRITY: original conclusion projection candidate inventory")?;
  for row in result["candidateRules"].as_array().into_iter().flatten(){
   let a=&row["actualCurrentExecutableCandidateRule"];let id=hash(&json!([a["premises"],a["conclusion"]]));
   let mut row=row.clone();let mapping=hash(&json!([descriptor,row["mappingDigest"]]));row["mappingDigest"]=json!(mapping);
   row["actualSourceConclusionRoleProjection"]=json!({"body":descriptor,"digest":hash(&descriptor),"actualProjectedSourceRuleDigest":hash(&json!(transformed))});
   candidates.entry(id).or_insert(row);
  }
  if result["complete"]==true{
   state["completedVariants"]=json!(state["completedVariants"].as_u64().unwrap_or(0).saturating_add(1));state["variantCursor"]=Value::Null;state["variantPrepared"]=json!(false);
   if advance(&mut indices,&b){state["indices"]=json!(indices);}else{state["done"]=json!(true);}
  }else{state["variantCursor"]=result["checkpoint"].clone();blocker=result["blocker"].clone();break;}
 }
 let complete=state["done"]==true;let candidates=state["candidates"].as_object().ok_or("E_INTEGRITY: current conclusion projection alternatives")?.values().cloned().collect::<Vec<_>>();
 Ok(json!({"candidateRules":candidates,"complete":complete,"used":used,"actualPendingInputRoleSearchCount":if complete{0}else{1},"actualCompletedOriginalConclusionProjectionVariants":state["completedVariants"],"checkpoint":{"digest":hash(&state),"body":state},"blocker":blocker,"actualSearchUsedCurrentOutcomeLabel":false,"actualCurrentOutcomeEstablished":false,"externalEffectsAuthorized":false}))
}
