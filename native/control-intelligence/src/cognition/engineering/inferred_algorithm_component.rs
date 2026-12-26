//! Reopen a separately reviewed invented algorithm as an actual callable
//! subsystem. The original source examples and independently authored
//! acceptance are replayed from exact text; no result assertion or claimed
//! model competence substitutes for executing the owned canonical program.
use super::{analysis,digest,nonempty,source_projection,transfer_learning::Budget};
use super::repository_system_invention::{examples,shape};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::AtomicBool};
pub(super) struct Component{pub root:String,pub name:String,pub program:Value,pub input:Value,pub output:Value,pub binding:Value}
fn hash(x:&str)->String{asterion_store::persistence::hash(x.as_bytes())}
fn sets(x:&Value)->Option<BTreeMap<String,BTreeSet<String>>>{let mut out=BTreeMap::new();for(k,v)in x.as_object()?{let rows=v.as_array()?;let s=rows.iter().map(Value::to_string).collect::<BTreeSet<_>>();if s.len()!=rows.len(){return None;}out.insert(k.clone(),s);}Some(out)}
fn equivalent(relational:bool,a:&Value,b:&Value)->bool{if relational{sets(a).zip(sets(b)).is_some_and(|(x,y)|x==y)}else{a==b}}
pub(super) fn acquire(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Component,String>{
 let a=&q["artifact"];let root=nonempty(a,"sourceRoot")?;let original=nonempty(a,"originalObjective")?;let p=&a["program"];analysis::pure_closed(p)?;
 let relational=a["schema"]=="asterion.control.independent-relational-algorithm/1";
 if !(relational&&a["state"]=="native-independent-recursive-algorithm-package-proposed"||a["schema"]=="asterion.control.independent-sequence-algorithm/1"&&a["state"]=="native-independent-variable-length-algorithm-package-proposed")||a["frozenProgramDigest"]!=digest("control.target-source-program",p)?||a["productionActivationAuthorized"]!=false||a["publicationAuthorized"]!=false||a["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: isolated independent algorithm proposal required".into());}
 let source=&q["originalObjectiveDocument"];let objective=nonempty(source,"text")?;if objective!=original||source["sha256"]!=hash(&objective){return Err("E_PROVENANCE: separately retained exact original algorithm objective required".into());}
 let fit=examples(&objective)?;if fit.len()<3{return Err("E_EVIDENCE: original construction observations missing".into());}
 let fit_rows=fit.iter().map(|r|json!({"input":r.input,"output":r.output,"sourceSpan":[r.span.0,r.span.1]})).collect::<Vec<_>>();if a["objectiveExamples"]!=json!(fit_rows){return Err("E_INTEGRITY: algorithm construction examples changed".into());}
 let source_doc=&q["independentEvaluationDocument"];let accept=nonempty(source_doc,"text")?;if source_doc["sha256"]!=hash(&accept)||source_doc["sourceRoot"]==source["sourceRoot"]||source_doc["sourceRoot"]==root||hash(&accept)==hash(&objective){return Err("E_PROVENANCE: distinct original independent algorithm acceptance required".into());}
 let held=examples(&accept)?;let recorded=a["independentFrozenObjectiveEvaluation"].as_array().ok_or("E_EVIDENCE: actual independent evaluation rows required")?;
 if held.len()<2||held.len()!=recorded.len(){return Err("E_EVIDENCE: independent algorithm evidence extent changed".into());}
 let input=shape(&fit.iter().map(|r|r.input.clone()).collect::<Vec<_>>());let output=shape(&fit.iter().map(|r|r.output.clone()).collect::<Vec<_>>());
 if a["derivedPublicInputInterface"]!=input||a["derivedPublicOutputInterface"]!=output{return Err("E_INTEGRITY: inventoried algorithm public interface changed".into());}
 for row in &fit{if !equivalent(relational,&b.run(p,&row.input,c)?["output"],&row.output){return Err("E_EVIDENCE: invented subsystem no longer satisfies original fit".into());}}
 for (r,recorded) in held.iter().zip(recorded){if fit.iter().any(|e|e.input==r.input)||recorded["input"]!=r.input||recorded["expected"]!=r.output||recorded["sourceSpan"]!=json!([r.span.0,r.span.1])||recorded["sourceSha256"]!=source_doc["sha256"]||recorded["matched"]!=true||!source_projection::matches_value_shape(&input,&r.input)?||!source_projection::matches_value_shape(&output,&r.output)?||!equivalent(relational,&b.run(p,&r.input,c)?["output"],&r.output){return Err("E_EVIDENCE: independent original subsystem assessment changed".into());}}
 let pin=nonempty(a,"frozenProgramDigest")?;let binding=json!({"kind":"reopened-originally-invented-algorithm","algorithmSchema":a["schema"],"frozenAlgorithmProgramDigest":pin,"objectiveSourceRoot":source["sourceRoot"],"objectiveSha256":source["sha256"],"independentSourceRoot":source_doc["sourceRoot"],"independentSha256":source_doc["sha256"],"exactOriginalFitReplayed":fit.len(),"exactIndependentAcceptanceReplayed":held.len(),"originalObligationContract":a["originalObligationContract"],"outputOrderSemantics":if relational{"unordered-relation-sets"}else{"exact-original-observed-output"},"actualTargetPackageExecutionEstablished":false});
 Ok(Component{root,name:format!("invented_algorithm_{}",&pin[..16]),program:p.clone(),input,output,binding})
}
