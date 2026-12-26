//! Construct a candidate revision while conserving all original objective
//! obligations. A lexical relation alone never licenses removing an original
//! obligation. Exact single-role substitutions are represented as byte edits;
//! other cases produce additive, explicitly unresolved constraints.
use super::*;
fn span(v:&Value,text:&str)->Option<(usize,usize)>{let a=v[0].as_u64()?as usize;let b=v[1].as_u64()?as usize;if a>=b{return None;}text.get(a..b)?;Some((a,b))}
fn roles(v:&Value)->BTreeMap<String,Vec<&Value>>{
 let mut out:BTreeMap<String,Vec<&Value>>=BTreeMap::new();for r in v["originalArgumentRoles"].as_array().into_iter().flatten(){if let Some(role)=r["role"].as_str(){out.entry(role.into()).or_default().push(r);}}out
}
fn scope(v:&Value)->Vec<String>{v["attachedModifierHypotheses"].as_array().into_iter().flatten().map(|r|json!([r["token"]["dependentRole"],r["token"]["originalText"],r["negativePolaritySignal"],r["quantitySignal"]]).to_string()).collect()}
fn edit_candidates(original:&str,correction:&str,prior:&Value,next:&Value)->Vec<Value>{
 let mut edits=vec![];
 for old in prior["candidateObligations"].as_array().into_iter().flatten(){
  for new in next["candidateObligations"].as_array().into_iter().flatten(){
   let p=normalize(old["originalPredicate"].as_str().unwrap_or(""));if p.is_empty()||p!=normalize(new["originalPredicate"].as_str().unwrap_or("")){continue;}
   if old["negativeDirectiveSignal"]!=new["negativeDirectiveSignal"]||scope(old)!=scope(new){continue;}
   let a=roles(old);let b=roles(new);if a.keys().collect::<Vec<_>>()!=b.keys().collect::<Vec<_>>(){continue;}
   let mut changes=vec![];let mut shared=vec![];let mut invalid=false;
   for (k,ar) in &a{
    let Some(br)=b.get(k)else{invalid=true;break;};if ar.len()!=1||br.len()!=1{invalid=true;break;}
    let (Some((x,y)),Some((u,v)))=(span(&ar[0]["originalSpan"],original),span(&br[0]["originalSpan"],correction))else{invalid=true;break;};
    if normalize(&original[x..y])==normalize(&correction[u..v]){shared.push(json!({"role":k,"originalSpan":[x,y],"correctionSpan":[u,v]}));}
    else{changes.push(json!({"role":k,"originalSpan":[x,y],"expectedOriginalText":&original[x..y],"replacementSourceSpan":[u,v],"replacementText":&correction[u..v]}));}
   }
   if invalid||shared.is_empty()||changes.len()!=1{continue;}
   edits.push(json!({"originalClauseId":old["clauseId"],"correctionClauseId":new["clauseId"],"exactPredicate":p,"sameContextRoleWitnesses":shared,"edit":changes.remove(0),"originalScopeSignalsUnchanged":true,"requiresOwnerConfirmation":true}));
  }
 }
 edits
}
pub(super) fn construct(s:&Interaction,original:&str,w:&Value,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let correction=w["originalOwnerText"].as_str().unwrap_or(&s.text);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let model=match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(json!({"state":"source-revision-uncompiled","originalObjectiveRetained":true,"correctionPreserved":true})),Err(e)=>return Err(e)};
 // A Work objective's own language is independent of the current
 // correction utterance. Only use English structural replay if present.
 let graph=control_language_structure::analyze(model,original,memory,cancel)?;
 let prior=control_language_structure::objective::source_contract_from_graph(model,original,&graph,&Value::Null)?;
 let next=&w["sourceObligationContract"];
 let edits=if w["language"]=="en"{edit_candidates(original,correction,&prior,next)}else{vec![]};
 let (candidate,kind,old_edit)=if let [edit]=edits.as_slice(){
  let e=&edit["edit"];if let Some((a,b))=span(&e["originalSpan"],original){let mut candidate=original.to_owned();candidate.replace_range(a..b,e["replacementText"].as_str().unwrap_or(""));(candidate,"exact-single-role-substitution-proposal",Some((a,b)))}else{(format!("{original}\n\nOwner correction to reconcile: {correction}"),"additive-unresolved-amendment",None)}
 }else{(format!("{original}\n\nOwner correction to reconcile: {correction}"),"additive-unresolved-amendment",None)};
 let untouched=prior["sourceTokens"].as_array().into_iter().flatten().filter_map(|t|span(&t["originalSpan"],original).filter(|(a,b)|old_edit.is_none_or(|(x,y)|*b<=x||*a>=y)).map(|(a,b)|json!({"originalSpan":[a,b],"literalText":&original[a..b]}))).collect::<Vec<_>>();
 // Structural replay is separate from edit construction; it does not
 // verify fulfillment. All untouched bytes are retained exactly by splice.
 let replay=control_language_structure::analyze(model,&candidate,memory,cancel).ok().and_then(|g|control_language_structure::objective::source_contract_from_graph(model,&candidate,&g,&Value::Null).ok());
 Ok(json!({"kind":kind,"originalObjectiveSha256":prior["originalSha256"],"originalStructureRevision":prior["sourceStructureRevision"],"originalObligationCount":prior["candidateObligations"].as_array().map(Vec::len),"candidateObjective":candidate,"candidateObjectiveSha256":asterion_store::persistence::hash(candidate.as_bytes()),"sourceEditAlternatives":edits,"untouchedOriginalTokenReceipts":untouched,"candidateStructuralReplay":replay,"originalBytesOutsideProposedEditPreserved":true,"wholeObjectiveSemanticallyReconciled":false,"requiresOwnerConfirmation":true,"externalEffectsAuthorized":false}))
}
