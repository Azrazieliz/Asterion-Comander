//! Native source-defined row-level pipeline readiness. This is a pure
//! relation over exact durable source template and occurrence states, not
//! authority to prepare, approve, or execute a network request.
use super::*;
type R<T>=Result<T,String>;
fn input(path:&str)->Value{json!({"op":"input","path":path})}
fn constant(v:Value)->Value{json!({"op":"const","value":v})}
fn eq(a:Value,z:Value)->Value{json!({"op":"compare","operator":"eq","args":[a,z]})}
pub(super) fn derive(stages:&[Value],b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 let ids=stages.iter().map(|r|nonempty(r,"id")).collect::<R<BTreeSet<_>>>()?;let mut rows=BTreeMap::<String,(String,BTreeSet<String>)>::new();let mut body=constant(json!(false));
 for stage in stages.iter().rev(){let Some(parent)=stage["cardinality"]["actualPerOccurrencePredecessor"].as_str()else{continue;};let id=nonempty(stage,"id")?;let mut deps=stage["dependencies"].as_array().ok_or("E_SCOPE: original row predecessor relation")?.iter().map(|v|v.as_str().map(str::to_owned).ok_or("E_TYPE: original row dependency identity".into())).collect::<R<BTreeSet<_>>>()?;
 if !deps.remove(parent)||!deps.is_subset(&ids)||parent==id||!ids.contains(parent){return Err("E_INTEGRITY: original occurrence predecessor is not an actual source dependency".into());}let previous=stages.iter().find(|r|r["id"]==parent).ok_or("E_INTEGRITY: original source occurrence parent absent")?;if previous["cardinality"]["actualTargetGatherPath"]!=stage["cardinality"]["actualSourceListPath"]{return Err("E_INTEGRITY: original per-occurrence dataflow source changed".into());}
 let parent_state=input(&format!("/states/{}",ptr(parent)));let parent_open=json!({"op":"or","items":[eq(parent_state.clone(),constant(json!("expanded"))),eq(parent_state,constant(json!("completed")))]});
 let mut items=vec![parent_open,eq(input("/predecessorOccurrenceState"),constant(json!("completed")))];items.extend(deps.iter().map(|d|eq(input(&format!("/states/{}",ptr(d))),constant(json!("completed")))));
 let cond=json!({"op":"and","items":items});body=json!({"op":"if","condition":eq(input("/stage"),constant(json!(id))),"then":cond,"else":body});rows.insert(id,(parent.into(),deps));
 }
 if rows.is_empty(){return Ok(None);}let p=program(body,&BTreeMap::new());super::super::super::analysis::pure_closed(&p)?;let mut evidence=vec![];
 for(id,(parent,other))in &rows{for parent_state in ["pending","expanded","completed"]{for occurrence in ["pending","completed"]{for changed in std::iter::once(None).chain(other.iter().map(Some)){let mut states=ids.iter().map(|k|(k.clone(),"completed".to_owned())).collect::<BTreeMap<_,_>>();states.insert(parent.clone(),parent_state.into());if let Some(d)=changed{states.insert(d.clone(),"pending".into());}let expected=matches!(parent_state,"expanded"|"completed")&&occurrence=="completed"&&other.iter().all(|d|states[d]=="completed");let actual=b.run(&p,&json!({"stage":id,"states":states,"predecessorOccurrenceState":occurrence}),c)?;if actual["output"]!=json!(expected){return Err("E_INTEGRITY: native source row readiness disagrees with original occurrence dependency".into());}evidence.push(json!({"actualStage":id,"actualOriginalPredecessorTemplateState":parent_state,"actualOriginalPredecessorOccurrenceState":occurrence,"actualChangedOtherDependency":changed,"actualSeparateSourceReadinessReference":expected,"actualNativeSourceReadiness":actual["output"],"actualNativeReceipt":actual["receipt"]}));}}}}
 let digest=digest("control.service.source-occurrence-readiness",&p)?;
 Ok(Some(json!({"schema":"asterion.control.original-source-occurrence-readiness/1","program":p,"actualSourceOccurrenceReadinessProgramDigest":digest,"actualNativeIndependentTopologyComparisons":evidence,"actualNetworkExecutionAuthorized":false,"actualHostExecutionEstablished":false})))
}
