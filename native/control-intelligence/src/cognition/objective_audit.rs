//! Shared read-only independent source obligation ledger. It distinguishes
//! preservation of the original request, candidate coverage, and actual
//! independent outcome evidence. A producer's assertions never certify itself.
use serde_json::{json,Value};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool,Ordering};
fn span(v:&Value,text:&str)->Option<(usize,usize)>{
 let a=usize::try_from(v.get(0)?.as_u64()?).ok()?;let b=usize::try_from(v.get(1)?.as_u64()?).ok()?;
 if a>=b||text.get(a..b).is_none(){return None;}Some((a,b))
}
pub(super) fn execute(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let text=q["originalObjective"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_OBJECTIVE: exact original source required")?;
 let pin=crate::voice::scorer::sha256(text.as_bytes());if q["originalSha256"]!=pin{return Err("E_OBJECTIVE: original objective bytes changed".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);
 use control_language_structure::{embedded,embedded_boundary,embedded_semantic,objective};
 let model=embedded::model(memory)?;let semantic=embedded_semantic::model(model,memory)?;
 let boundary=embedded_boundary::model(memory)?;
 let contract=objective::source_contract(model,Some(semantic),Some(boundary),text,memory,c)?;
 review_contract(q,&contract,c)
}
/// Reuse the independent literal inventory already produced by the shared
/// original-objective interpreter. No candidate can manufacture an outcome
/// from this inventory, and callers need not invoke the language parser again.
pub(super) fn review_contract(q:&Value,contract:&Value,c:&AtomicBool)->Result<Value,String>{
 let text=q["originalObjective"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_OBJECTIVE: exact original source required")?;
 let pin=crate::voice::scorer::sha256(text.as_bytes());
 if q["originalSha256"]!=pin||contract["schema"]!="asterion.control.original-objective-obligation-graph/1"||
    contract["originalObjective"]!=text||contract["originalSha256"]!=pin||
    contract["generatedCandidateConsulted"]!=false||contract["actualObjectiveFulfillmentEstablished"]!=false||
    contract["externalEffectsAuthorized"]!=false{return Err("E_OBJECTIVE: original source obligation contract changed".into());}
 let direct=q["candidateTrace"].as_array();let mut admitted=BTreeSet::<(usize,usize)>::new();let mut malformed=vec![];
 for(i,row)in direct.into_iter().flatten().enumerate(){
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: independent objective audit".into());}
  if let Some((a,b))=span(&row["originalSpan"],text){
   if row["originalText"]==text.get(a..b).unwrap_or(""){admitted.insert((a,b));continue;}
  }
  malformed.push(i);
 }
 let covered=|v:&Value|span(v,text).is_some_and(|(a,b)|admitted.iter().any(|(x,y)|*x<=a&&b<=*y));
 let mut obligations=vec![];
 for row in contract["candidateObligations"].as_array().into_iter().flatten(){
  let role_rows=row["originalArgumentRoles"].as_array().into_iter().flatten().collect::<Vec<_>>();
  let missing=role_rows.iter().filter(|v|!covered(&v["originalSpan"])).map(|v|&v["originalSpan"]).collect::<Vec<_>>();
  obligations.push(json!({"clauseId":row["clauseId"],"predicateOriginalText":row["originalPredicate"],
      "candidateTracePreservesPredicate":covered(&row["predicateSpan"]),"candidateUnrepresentedArgumentSpans":missing,
      "semanticScopeAlternatives":row["semanticScopeAlternatives"],"negativeDirectiveSignal":row["negativeDirectiveSignal"],
      "outcomeStatus":"independent-observation-required"}));
 }
 let missing_modifiers=contract["sourceModifierSignals"].as_array().into_iter().flatten().filter(|m|!covered(&m["token"]["originalSpan"])).cloned().collect::<Vec<_>>();
 let candidate_preserves=q["candidateOriginalObjective"].as_str().is_some_and(|s|s==text);
 let candidate_claim=q["producerClaimsObjectiveComplete"]==true;
 Ok(json!({"schema":"asterion.control.original-objective-independent-review/1","originalObjectiveSha256":pin,
    "originalObjectiveContract":contract,"sourceObligationInventoryReused":true,"candidateKeptExactOriginalObjective":candidate_preserves,
    "candidateSourceTraceSpanCount":admitted.len(),"invalidCandidateSourceTraceIndices":malformed,
    "obligationCoverage":obligations,"candidateUnrepresentedModifierSignals":missing_modifiers,
    "producerCompletionClaim":candidate_claim,"producerClaimUsedAsOutcomeEvidence":false,
    "actualObjectiveFulfillmentEstablished":false,"independentOutcomeEvidenceRequired":true,"externalEffectsAuthorized":false}))
}
