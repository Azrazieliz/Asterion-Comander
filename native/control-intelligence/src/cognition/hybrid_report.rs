//! Terminal native document production from previously completed actual
//! workflow read receipts. Reuse Asterion's owned report/codec machinery,
//! preserve exact source lineage and artifact identities, never publish.
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::AtomicBool;
use super::{field,pin,integration_report};
pub(super) fn actual_sources(node:&Value,cursor:&Value)->Result<Vec<Value>,String>{
 let names=node["sourceNodes"].as_array().filter(|v|!v.is_empty()).ok_or("E_EVIDENCE: report requires actual observation dependencies")?;
 let mut seen=BTreeSet::new();let rows=cursor["receipts"].as_array().ok_or("E_TYPE: retained workflow node receipts")?;let mut result=Vec::new();
 for name in names{let name=name.as_str().ok_or("E_TYPE: report source node")?;if !seen.insert(name){return Err("E_SCOPE: duplicate report observation source".into());}
  let source=rows.iter().find(|r|r["node"]==name&&matches!(r["kind"].as_str(),Some("read"|"conditional-read"))).ok_or("E_EVIDENCE: report source read has not completed")?;
  let r=&source["receipt"]["observation"];let root=field(&source["receipt"],"sourceRoot")?;
  let raw=field(r,"payloadJson")?;if r["schema"]!="asterion.control.integration-observation/1"||r["observedOnly"]!=true||r["externalEffectsAuthorized"]!=false||r["payloadSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){return Err("E_INTEGRITY: report source observation changed".into());}
  result.push(json!({"sourceRoot":root,"observation":r}));
 }Ok(result)
}
fn actual_analyses(node:&Value,cursor:&Value,actual:&[Value])->Result<Vec<Value>,String>{
 let mut analyses=Vec::new();for name in node["analysisNodes"].as_array().into_iter().flatten(){let name=name.as_str().ok_or("E_TYPE: research analysis node")?;let result=cursor["outputs"].get(name).ok_or("E_EVIDENCE: completed research analysis unavailable")?;let expected=result["sourceReceiptDigests"].as_array().ok_or("E_TYPE: research source receipts")?;
 let mut subset=Vec::new();for digest in expected{let row=actual.iter().find(|r|r["observation"]["payloadSha256"]==*digest).ok_or("E_EVIDENCE: research report source not admitted")?;subset.push(row.clone());}super::hybrid_research::validate_result(result,&subset)?;analyses.push(result.clone());}Ok(analyses)
}
fn artifact_pins(report:&Value)->Result<Vec<Value>,String>{
 let artifacts=report["generatedArtifacts"].as_array().filter(|v|!v.is_empty()).ok_or("E_EVIDENCE: actual report artifacts missing")?;
 let mut out=Vec::new();for a in artifacts{let name=field(a,"filename")?;let sha=field(a,"sha256")?;
  if let Some(raw)=a["source"].as_str(){if asterion_store::persistence::hash(raw.as_bytes())!=sha{return Err("E_INTEGRITY: generated textual artifact bytes changed".into());}}
  else if let Some(bytes)=a["bytes"].as_array(){let raw=bytes.iter().map(|b|b.as_u64().filter(|v|*v<=255).map(|v|v as u8).ok_or("E_TYPE: exact document byte")).collect::<Result<Vec<_>,_>>()?;
   if asterion_store::persistence::hash(&raw)!=sha{return Err("E_INTEGRITY: generated document bytes changed".into());}
  }else{return Err("E_EVIDENCE: generated artifact has no actual source or bytes".into());}
  out.push(json!({"filename":name,"mime":a["mime"],"sha256":sha}));
 }Ok(out)
}
pub(super) fn create(node:&Value,cursor:&Value,grant:&Value,cancel:&AtomicBool)->Result<(Value,Value),String>{
 let actual=actual_sources(node,cursor)?;let objective=field(node,"objective")?;let analyses=actual_analyses(node,cursor,&actual)?;
 let prior=&cursor["reportCursor"];let node_pin=pin("control.hybrid-workflow.report-node",node)?;
 let retained=if prior.is_null(){None}else{
  if prior["node"]!=node["id"]||prior["nodeDigest"]!=node_pin||prior["run"]!=cursor["run"]||!prior["plan"].is_object(){return Err("E_INTEGRITY: retained report source node changed".into());}
  Some(&prior["plan"])
 };
 let report=integration_report::create_with_retained(&json!({"objective":objective,"sourceRoot":cursor["run"],"observations":actual,"researchAnalyses":analyses,"hybridRetainedCursor":true,"grant":grant}),retained,cancel)?;
 if report["state"]=="suspended"{let mut blocker=report["blocker"].clone();
  if report["nativeReportPlan"].is_object(){blocker["nativeReportCursor"]=json!({"node":node["id"],"nodeDigest":node_pin,"run":cursor["run"],"plan":report["nativeReportPlan"]});}return Ok((Value::Null,blocker));}
 if report["schema"]!="asterion.control.source-evidence-document/1"||report["state"]!="native-document-created"||report["actualConventionalDocumentEncoded"]!=true||report["externalEffectsAuthorized"]!=false||report["publicationAuthorized"]!=false{return Err("E_EVIDENCE: native report output not established".into());}
 let source_digests=actual.iter().map(|r|r["observation"]["payloadSha256"].clone()).collect::<Vec<_>>();if report["sourceReceiptDigests"]!=json!(source_digests){return Err("E_INTEGRITY: report source receipt lineage changed".into());}
 let evidence=json!({"state":"native-document-created","reportDigest":pin("control.hybrid-workflow.report",&report)?,"sourceNodes":node["sourceNodes"],"sourceReceiptDigests":source_digests,"researchAnalysisDigests":analyses.iter().map(|r|pin("control.hybrid-workflow.research",r)).collect::<Result<Vec<_>,_>>()?,"actualArtifactPins":artifact_pins(&report)?,"actualConventionalDocumentEncoded":true,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 Ok((report,evidence))
}
pub(super) fn validate(node:&Value,cursor:&Value,report:&Value,evidence:&Value)->Result<(),String>{
 let actual=actual_sources(node,cursor)?;let analyses=actual_analyses(node,cursor,&actual)?;let analysis_digests=analyses.iter().map(|r|pin("control.hybrid-workflow.research",r)).collect::<Result<Vec<_>,_>>()?;let source_digests=actual.iter().map(|r|r["observation"]["payloadSha256"].clone()).collect::<Vec<_>>();
 if report["schema"]!="asterion.control.source-evidence-document/1"||report["state"]!="native-document-created"||report["actualConventionalDocumentEncoded"]!=true||report["sourceReceiptDigests"]!=json!(source_digests)||
 !analysis_digests.is_empty()&&evidence["researchAnalysisDigests"]!=json!(analysis_digests)||evidence["state"]!="native-document-created"||evidence["sourceNodes"]!=node["sourceNodes"]||evidence["sourceReceiptDigests"]!=json!(source_digests)||evidence["actualArtifactPins"]!=json!(artifact_pins(report)?)||evidence["reportDigest"]!=pin("control.hybrid-workflow.report",report)?||
 evidence["externalEffectsAuthorized"]!=false||evidence["publicationAuthorized"]!=false{return Err("E_INTEGRITY: retained report artifact or source lineage changed".into());}Ok(())
}
