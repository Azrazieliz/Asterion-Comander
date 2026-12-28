//! Source-derived analytical deliverables. Original owner-reviewed Office
//! bytes are acquired, projected and analyzed by the same native interpreter;
//! no service observation is fabricated and no publication is implied.
use serde_json::{json,Value};use std::sync::atomic::AtomicBool;use super::super::integration_office::Table;
fn cell(v:&Value)->Value{if v.is_string()||v.is_number()||v.is_boolean(){v.clone()}else if v.is_null(){Value::Null}else{json!(v.to_string())}}
pub(super) fn build(q:&Value,model:&Value,memory:u64,budget:&mut asterion_store::owned_inference::Budget,cancel:&AtomicBool)->Result<Value,String>{
 let answer=super::analysis::answer(q,model,memory,cancel)?;if answer["state"]!="answered"{return Ok(json!({"schema":"asterion.control.original-office-analysis-deliverable/1","state":"unresolved","analysis":answer,"artifacts":[],"publicationAuthorized":false,"originalModified":false}));}
 let objective=super::required(q,"objective")?;let sha=super::required(q,"sha256")?;let root=super::required(q,"sourceRoot")?;let plan=&answer["derivedQuery"];
 let operation=plan["operation"].as_str().ok_or("E_EVIDENCE: original computation identity")?;let mut tables=Vec::new();
 let rows=if let Some(rows)=plan["results"].as_array(){rows.iter().map(|r|vec![cell(&r["group"]),cell(&r["value"]),json!(r["rowCount"].to_string()),json!(sha)]).collect::<Vec<_>>()}else if matches!(operation,"ratio"|"percentage"){vec![vec![json!(operation),cell(&plan["result"]),json!("2 observed operands"),json!(sha)]]}else{return Err("E_EVIDENCE: unsupported computed output schema".into());};
 tables.push(Table{title:format!("Computed {operation} of {}",plan["measure"].as_str().or_else(||plan["numeratorPath"].as_str()).unwrap_or("selected source records")),columns:vec!["Group".into(),"Computed value".into(),"Scope count".into(),"originalArchiveSha256".into()],rows,provenance:sha.into()});
 let witnesses=answer["observationWitnesses"].as_array().ok_or("E_EVIDENCE: original analytical witness set")?;let mut entries=Vec::new();let mut seen=std::collections::BTreeSet::new();
 for w in witnesses{super::stop(cancel)?;let id=w["factId"].as_str().ok_or("E_EVIDENCE: original witness identity")?;if !seen.insert(id){continue;}let evidence=w.get("originalCellOrRowEvidence").ok_or("E_EVIDENCE: original exact witness provenance")?;
  entries.push(vec![json!(id),cell(&w["path"]),cell(&w["observedValue"]),cell(&evidence["sheet"]),cell(&evidence["sourceCell"]["address"]),cell(&evidence["headerCell"]),cell(&evidence["part"]),cell(&evidence["partSha256"]),json!(sha)]);
 }
 tables.push(Table{title:"Original observation witnesses".into(),columns:["factId","observedPath","observedValue","worksheet","sourceCell","headerCell","originalPart","originalPartSha256","originalArchiveSha256"].into_iter().map(str::to_owned).collect(),rows:entries,provenance:sha.into()});
 tables.push(Table{title:"Analytical provenance".into(),columns:vec!["Field".into(),"Value".into()],rows:vec![vec![json!("Owner-selected source"),json!(root)],vec![json!("Original SHA-256"),json!(sha)],vec![json!("Original objective"),json!(objective)],vec![json!("Result explanation"),cell(&answer["answer"])],vec![json!("Computation"),cell(plan)],vec![json!("Coverage"),json!("Exact original typed cell witnesses, with computed pure formula values identified separately; not complete worksheet interpretation.")]],provenance:sha.into()});
 let artifacts=super::super::integration_office::encode_tables(objective,&tables,budget,cancel)?;
 Ok(json!({"schema":"asterion.control.original-office-analysis-deliverable/1","state":"candidate-produced","originalSource":root,"originalSha256":sha,"analysis":answer,"artifacts":artifacts,"originalModified":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"serviceReceiptsInvented":false}))
}
