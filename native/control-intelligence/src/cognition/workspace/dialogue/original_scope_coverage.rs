//! Map independently replayed native source scopes back to the common
//! executive's exact original obligation identities. Merely containing the
//! original text or interpreting a predicate does not qualify an unrelated
//! directive, a factual observation, or a requested external effect.
use super::*;
fn span(text:&str,v:&Value)->Option<[usize;2]>{let a=usize::try_from(v[0].as_u64()?).ok()?;let b=usize::try_from(v[1].as_u64()?).ok()?;(a<b&&text.get(a..b).is_some()).then_some([a,b])}
fn sha(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn exact_bytes(text:&str,region:[usize;2],covered:&[[usize;2]])->bool{text[region[0]..region[1]].char_indices().all(|(i,ch)|ch.is_whitespace()||{let start=region[0]+i;let end=start+ch.len_utf8();covered.iter().any(|r|r[0]<=start&&end<=r[1])})}
pub(super) fn coverage(s:&Interaction,contract:&Value,clause:u64,covered_token_ids:&BTreeSet<u64>,role:&str,proof_digest:&str)->Result<Option<Value>,String>{
 if contract["schema"]!="asterion.control.original-objective-obligation-graph/1"||contract["originalObjective"]!=s.text||contract["originalSha256"]!=sha(&s.text)||covered_token_ids.is_empty(){return Ok(None);}
 let Some(rows)=contract["candidateObligations"].as_array()else{return Ok(None);};let matching=rows.iter().filter(|r|r["clauseId"]==clause).collect::<Vec<_>>();let [row]=matching.as_slice()else{return Ok(None);};
 let Some(predicate)=span(&s.text,&row["predicateSpan"])else{return Ok(None);};if row["originalPredicate"].as_str()!=s.text.get(predicate[0]..predicate[1]){return Ok(None);}
 let Some(tokens)=contract["sourceTokens"].as_array()else{return Ok(None);};let mut covered=vec![];let mut witnesses=vec![];
 for id in covered_token_ids{let Some(token)=tokens.iter().find(|t|t["tokenId"]==*id)else{return Ok(None);};let Some(region)=span(&s.text,&token["originalSpan"])else{return Ok(None);};if token["originalText"].as_str()!=s.text.get(region[0]..region[1]){return Ok(None);}covered.push(region);witnesses.push(json!({"tokenId":id,"originalSpan":region,"originalText":token["originalText"]}));}
 if !covered_token_ids.contains(&clause)||!tokens.iter().any(|r|r["tokenId"]==clause&&r["originalSpan"]==row["predicateSpan"]){return Ok(None);}
 let Some(mut required_spans)=row["sourceSpans"].as_array().into_iter().flatten().map(|v|span(&s.text,v)).collect::<Option<Vec<_>>>()else{return Ok(None);};required_spans.push(predicate);
 if required_spans.iter().any(|r|!exact_bytes(&s.text,*r,&covered)){return Ok(None);}let a=required_spans.iter().map(|r|r[0]).min().unwrap_or(predicate[0]);let b=required_spans.iter().map(|r|r[1]).max().unwrap_or(predicate[1]);let original=s.text.get(a..b).ok_or("E_INTEGRITY: exact original clause span")?;
 let requested=control_language_structure::discourse::requested_content_clauses(contract);let selected=requested.iter().any(|r|r["clauseId"]==clause);let primary=super::super::source_requested_operation::primary_scope(row,rows);let constraint=row["negativeDirectiveSignal"]==true||row["parentRelation"]=="advcl"&&selected;
 let kind=if constraint{"constraint"}else if primary&&selected{"requested-outcome"}else{"context-or-dependent-meaning"};let required=constraint||primary&&selected;
 let obligation_id=digest("control.original-objective-obligation",&json!([s.source,sha(&s.text),[a,b],kind,row["clauseId"],row["predicateSpan"]]))?;
 // A role is a proof of source meaning in the indicated context only.
 // Never infer that a requested action or independent world constraint
 // was satisfied by a read-only relation/conditional evaluation.
 let directive=row["directiveMorphology"]==true;
 Ok(Some(json!({"clauseId":clause,"predicateSpan":predicate,"originalSpan":[a,b],"originalClauseSha256":sha(original),"obligationId":obligation_id,"actualOriginalOwnerSource":s.source,"actualOriginalObjectiveSha256":sha(&s.text),"actualOriginalSourceOffset":s.source_text_origin_offset,"actualSourceContractRowDigest":digest("control.exact-verified-source-contract-row",row)?,"actualStructuralContractDigest":digest("control.original-objective-structure",contract)?,"actualSourceContractObligationKind":kind,"actualSourceContractObligationRequired":required,"actualSourceProofCoverageRole":role,"actualCoveredSourceTokenSpans":witnesses,"actualExactSourceProofDigest":proof_digest,"actualCompleteOriginalClauseScopeReplayed":true,"actualOriginalDirectiveMorphology":directive,"actualDirectiveExecutionEstablished":false,"actualWorldFactOrExternalEffectEstablished":false,"actualExternalEffectAuthorityChanged":false})))
}
