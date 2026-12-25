//! Counterfactual adjudication uses only the actual prior Work question and
//! the separately reviewed public interface. The reference is removed before
//! constructing a repair; no target tests are inserted or rewritten.
use super::*;
const A:&str="cognition.engineering.self.source_algorithm.repair_after_observation";
const R:&str="cognition.engineering.self.source_algorithm.evaluate_open_public_question";
pub(super) fn continuation(q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<Value>,String>{
 let op=q["operation"].as_str().unwrap_or("");if !matches!(op,A|R){if !q["hostPendingQuestion"].is_null()||!q["hostPublicObservations"].is_null(){return Err("E_SCOPE: host observations outside public diagnosis Work".into());}return Ok(vec![]);}
 let mut rows=q["hostPublicObservations"].as_array().filter(|v|v.len()<32).ok_or("E_EVIDENCE: exact prior public evidence ledger")?.clone();
 let question=&q["hostPendingQuestion"];let consumer=&question["publicConsumer"];let input=&question["actualInferredDiscriminatingInput"];
 if !input.is_object()||question["expectedResultNotAssertedByControl"]!=true||!question["possibleVisibleResultsAcrossAllRequirementsConsistentRepairs"].as_array().is_some_and(|v|v.len()>=2)||rows.iter().any(|r|&r["entry"]==consumer&&&r["input"]==input){return Err("E_EVIDENCE: new public separating input required".into());}
 let(expected,origin)=if op==A{(q.get("observedResult").ok_or("E_EVIDENCE: observed public result required")?.clone(),json!({"kind":"owner-reported-observation","empiricalIndependenceEstablished":false}))}else{
 let s=&q["referenceSnapshot"];let m=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);
 let target=rust_linker::import(&q["snapshot"],&nonempty(consumer,"path")?,&nonempty(consumer,"symbol")?,m/6,c)?;
 let mut matches=vec![];for (name,ent) in super::super::super::super::super::super::source_project_surface::ports(s,m/4,c)? {if name.split("::").last()==Some(nonempty(consumer,"symbol")?.as_str()){matches.push(ent);}}
 let [e]=matches.as_slice()else{return Err("E_SCOPE: unique matching independently reviewed public API unavailable".into());};
 let linked=rust_linker::import(s,&nonempty(e,"path")?,&nonempty(e,"symbol")?,m/6,c)?;
 let bs=&linked["binding"];let ts=&target["binding"];if linked["state"]!="linked"||target["state"]!="linked"||!ts["originalDeclaredValueSignature"].is_object()||ts["originalDeclaredValueSignature"]!=bs["originalDeclaredValueSignature"]||ts["parameters"]!=bs["parameters"]||ts["returnProjection"]!=bs["returnProjection"]{return Err("E_TYPE: reference public declared inputs or return interface differ".into());}
 let independent=authored::discover(s,e,&Value::Null,m/4,c)?.0;if independent.len()<2{return Err("E_EVIDENCE: independent source public contracts not found".into());}let mut checked=BTreeSet::new();for row in independent {let ev=&row["evidence"];if b.run(&linked["program"],&ev["input"],c)?["output"]!=ev["expected"]["value"]{return Err("E_EVIDENCE: source reference violates its own public contract".into());}checked.insert(ev["input"].to_string());}if checked.len()<2{return Err("E_EVIDENCE: distinct source-authored checks needed".into());}
 let actual=b.run(&linked["program"],input,c)?;(actual["output"].clone(),json!({"kind":"separate-reviewed-public-source-execution","referenceEntry":e,"referenceProgramDigest":linked["programDigest"],"actualReferenceContractCount":checked.len(),"actualQuestionRun":actual["receipt"],"independentAuthorshipEstablished":false}))};
 rows.push(json!({"entry":consumer,"input":input,"expected":expected,"question":question,"evidenceOrigin":origin}));Ok(rows)
}
pub(super) fn add_to_consumers(rows:&[Value],cs:&mut [Consumer])->Result<(),String>{for r in rows{let con=cs.iter_mut().find(|x|x.entry==r["entry"]).ok_or("E_SCOPE: prior public consumer no longer reachable")?;
 let v=&r["input"];if !v.as_object().is_some_and(|o|o.len()==con.site.parameters.len()&&con.site.parameters.iter().all(|k|o.contains_key(k)))||r.get("expected").is_none(){return Err("E_EVIDENCE: public observation shape changed".into());}
 if con.authored.iter().any(|a|a["evidence"]["input"]==*v){return Err("E_PROVENANCE: duplicate public evidence input".into());}
 con.authored.push(json!({"evidence":{"input":v,"expected":{"value":r["expected"]}}}));}Ok(())}
pub(super) fn replay(rows:&[Value],s:&Value,q:&Value,b:&mut Budget,c:&AtomicBool)->Result<Vec<Value>,String>{
 let m=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);let mut out=vec![];for row in rows {let e=&row["entry"];let p=rust_linker::import(s,&nonempty(e,"path")?,&nonempty(e,"symbol")?,m/4,c)?;if p["state"]!="linked"{return Err("E_SCOPE: actual question's original public workflow not linked".into());}let a=b.run(&p["program"],&row["input"],c)?;out.push(json!({"entry":e,"input":row["input"],"actual":a["output"],"matched":a["output"]==row["expected"],"receipt":a["receipt"]}));}Ok(out)
}
