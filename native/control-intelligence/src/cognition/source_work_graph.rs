//! Translate already reconstructed original source workflow executions into
//! portable typed dependency graphs. No endpoint, credential, observed value
//! or historical criterion becomes a new action. Current selected originals
//! must independently re-establish the complete role graph before reuse.
use super::{R,sha,st,cancelled,dependency_pattern};
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;
fn pin(v:&Value)->String{sha(&v.to_string())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn pins(v:&Value)->BTreeSet<String>{v.as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|hex(s)).map(str::to_owned).collect()}
/// Canonical topology ignores connector names and endpoint-specific fields;
/// preserve input type, coidentity, predecessor node and output role.
fn topology(pattern:&Value)->R<Value>{
 let nodes=pattern["dependencyRoles"].as_array().ok_or("E_INTEGRITY: original read dependency nodes")?;let mut external=BTreeMap::<String,usize>::new();let mut outputs=BTreeMap::<(u64,String),usize>::new();let mut normalized=Vec::new();
 for node in nodes{let mut edges=node["inputs"].as_array().cloned().ok_or("E_INTEGRITY: original read dependency role inputs")?;edges.sort_by_key(|r|(r["binding"].to_string(),r["type"].to_string(),r["producerRole"].to_string(),r["portRole"].to_string()));let mut shapes=Vec::new();for edge in edges{
 let typ=st(&edge,"type")?;if edge["binding"]=="fresh-reviewed-public-input"{let next=external.len();let role=*external.entry(st(&edge,"inputRole")?.into()).or_insert(next);shapes.push(json!({"type":typ,"binding":"fresh-reviewed-input","coidentityRole":role}));}
 else{let producer=edge["producerRole"].as_u64().ok_or("E_INTEGRITY: original predecessor")?;let next=outputs.len();let field=*outputs.entry((producer,st(&edge,"producerFieldRole")?.into())).or_insert(next);shapes.push(json!({"type":typ,"binding":"prior-observed-result","producerRole":producer,"producerFieldCoidentity":field}));}}
 normalized.push(json!({"nodeRole":node["nodeRole"],"typedPrerequisites":shapes,"effectClass":"separately-reviewed-read-only-source"}));}
 Ok(json!({"nodes":normalized,"outputRole":pattern["outputRole"],"distinctExternalInputRoles":external.len(),"distinctIntermediateResultRoles":outputs.len()}))
}
/// Exact original historical lineage includes every actual dependency read,
/// not just the terminal receipt used to materialize the selected field.
pub(super) fn actual_graphs(q:&Value,rows:&[Value],family:&str,c:&AtomicBool)->R<Vec<Value>>{
 let mut out=Vec::new();let mut seen=BTreeSet::<String>::new();
 for row in rows.iter().filter(|r|r["fieldFamilyDigest"]==family){cancelled(c)?;let id=st(row,"workId")?;let run=q["selectedRuns"].as_array().into_iter().flatten().find(|r|r["workId"]==id).ok_or("E_INTEGRITY: actual graph original Work missing")?;
 let result=&run["expectedNativeResult"];let definition=&result["sourceBoundReadDefinition"];let step=row["readStep"].as_u64().ok_or("E_INTEGRITY: actual graph output position")? as usize;let pattern=dependency_pattern(definition,step,c)?;let graph=topology(&pattern)?;
 let mut needed=BTreeSet::new();let mut todo=vec![step];while let Some(i)=todo.pop(){if !needed.insert(i){continue;}let ports=definition["steps"][i]["parameters"].as_object().ok_or("E_INTEGRITY: actual dependency input roles")?;for p in ports.values(){if p["source"]=="response"{todo.push(p["step"].as_u64().ok_or("E_INTEGRITY: actual prior dependency")? as usize);}}}
 let history=run["contractQuery"]["observations"].as_array().ok_or("E_INTEGRITY: actual dependency observation receipts")?;let mut receipts=BTreeSet::new();let mut response_pins=BTreeSet::new();
 for i in needed{let obs=&history.get(i).ok_or("E_INTEGRITY: unavailable original dependency read")?["observation"];let payload=st(obs,"payloadJson")?;let receipt=st(obs,"payloadSha256")?;if sha(payload)!=receipt||result["sourceReceiptDigests"].get(i)!=Some(&json!(receipt)){return Err("E_INTEGRITY: exact dependency receipt changed".into());}let envelope:Value=serde_json::from_str(payload).map_err(|_|"E_TYPE: original dependency observation envelope")?;let raw=st(&envelope,"responseText")?;let response=st(&envelope,"responseSha256")?;if sha(raw)!=response{return Err("E_INTEGRITY: exact original dependency response changed".into());}receipts.insert(receipt.to_owned());response_pins.insert(response.to_owned());}
 let identity=pin(&json!([row["workResultPin"],receipts,response_pins,graph]));if seen.insert(identity.clone()){out.push(json!({"graphDigest":pin(&graph),"typedGraph":graph,"originalWorkId":id,"originalWorkResultPin":row["workResultPin"],"originalDependencyReceiptPins":receipts,"originalDependencyResponseContentPins":response_pins,"actualSelectedFieldEvidenceDigest":row["rowDigest"],"actualExactReadDependencyClosureReplayed":true}));}
 }Ok(out)
}
pub(super) fn coverage(graphs:&[Value])->Vec<Value>{
 let mut grouped=BTreeMap::<String,Vec<&Value>>::new();for r in graphs{if let Some(id)=r["graphDigest"].as_str(){grouped.entry(id.into()).or_default().push(r);}}
 let mut out=Vec::new();for(id,mut rows)in grouped{rows.sort_by_key(|r|r["originalWorkResultPin"].to_string());
 let mut roots=BTreeSet::new();let mut receipts=BTreeSet::new();let mut content=BTreeSet::new();let mut independent=Vec::new();for r in rows{let rp=pins(&r["originalDependencyReceiptPins"]);let cp=pins(&r["originalDependencyResponseContentPins"]);let Some(work)=r["originalWorkResultPin"].as_str()else{continue;};if !hex(work)||rp.is_empty()||cp.is_empty()||roots.contains(work)||!rp.is_disjoint(&receipts)||!cp.is_disjoint(&content){continue;}roots.insert(work.to_owned());receipts.extend(rp);content.extend(cp);independent.push(r);}
 if independent.is_empty(){continue;}out.push(json!({"typedDependencyGraphDigest":id,"typedDependencyGraph":independent[0]["typedGraph"],"actualConstructionWitness":independent[0],"actualIndependentReproductionWitnesses":independent.iter().skip(1).collect::<Vec<_>>(),"actualIndependentOriginalExecutionCount":independent.len(),"sourceDisjointGraphReproductionEstablished":independent.len()>1,"semanticEquivalenceOrExternalWorldTruthEstablished":false}));}
 out
}
pub(super) fn frozen(q:&Value,roles:&[Value],rows:&[Value],c:&AtomicBool)->R<Value>{
 let mut stages=Vec::new();let mut old_work=BTreeSet::new();let mut old_receipts=BTreeSet::new();let mut old_content=BTreeSet::new();
 for r in roles{let role=st(r,"roleId")?;let family=st(r,"originalFieldFamilyDigest")?;let graph=actual_graphs(q,rows,family,c)?;for g in &graph{old_work.extend(g["originalWorkResultPin"].as_str().map(str::to_owned));old_receipts.extend(pins(&g["originalDependencyReceiptPins"]));old_content.extend(pins(&g["originalDependencyResponseContentPins"]));}
 stages.push(json!({"roleId":role,"requiredValueType":r["valueType"],"freshSourcePrerequisiteAlternatives":coverage(&graph),"nativeLocalOperationContract":r["originalObjectiveQueryConstraint"],"requiresFreshOwnerBinding":true}));}
 let body=json!({"schema":"asterion.control.portable-reviewed-source-execution-graph/1","stages":stages,"originalWorkResultPins":old_work,"originalDependencyReceiptPins":old_receipts,"originalDependencyResponseContentPins":old_content,"localExecutionOrder":["revalidate-selected-original-read-closure","bind-current-role-contract","execute-current-native-relational-operation","verify-editable-source-artifact-readback"],"historicalValuesRetained":false,"networkAuthorityRetained":false,"publicationAuthorityRetained":false,"externalEffectsAuthorized":false});
 Ok(json!({"digest":pin(&body),"body":body}))
}
pub(super) fn fresh(graph:&Value,role:&str,current:&[Value])->R<Value>{
 let b=&graph["body"];if graph["digest"]!=pin(b)||b["schema"]!="asterion.control.portable-reviewed-source-execution-graph/1"||b["historicalValuesRetained"]!=false||b["networkAuthorityRetained"]!=false||b["externalEffectsAuthorized"]!=false{return Err("E_INTEGRITY: exact portable source execution graph changed".into());}
 let original=b["stages"].as_array().into_iter().flatten().find(|r|r["roleId"]==role).ok_or("E_SCOPE: original graph role missing")?;let wp=pins(&b["originalWorkResultPins"]);let rp=pins(&b["originalDependencyReceiptPins"]);let cp=pins(&b["originalDependencyResponseContentPins"]);
 let fresh=current.iter().filter(|r|r["originalWorkResultPin"].as_str().is_some_and(|x|!wp.contains(x))&&pins(&r["originalDependencyReceiptPins"]).is_disjoint(&rp)&&pins(&r["originalDependencyResponseContentPins"]).is_disjoint(&cp)).cloned().collect::<Vec<_>>();
 let actual=coverage(&fresh);let shared=actual.iter().filter(|r|original["freshSourcePrerequisiteAlternatives"].as_array().is_some_and(|a|a.iter().any(|o|o["typedDependencyGraphDigest"]==r["typedDependencyGraphDigest"]&&o["sourceDisjointGraphReproductionEstablished"]==true))).cloned().collect::<Vec<_>>();
 Ok(json!({"roleId":role,"actualFreshDependencyCoverage":actual,"actualPreviouslyIndependentlyQualifiedGraphReproduced":!shared.is_empty(),"actualMatchedPortableDependencyAlternatives":shared,"allCurrentOriginalDependencyObservationsDisjointFromHistorical":fresh.len()==current.len(),"newNetworkReadExecuted":false,"semanticEquivalenceIndependentlyEstablished":false,"externalEffectsAuthorized":false}))
}
