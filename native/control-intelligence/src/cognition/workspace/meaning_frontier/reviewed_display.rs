//! Reopen the whole actually displayed semantic-clarification frontier in
//! the active foreground lease. Every adaptive narrowing stage retains its
//! earlier prompt and the exact native choice source, not a purported
//! assertion that the owner heard, understood or approved anything else.
use super::*;
const V1:&str="asterion.control.elysium-native-semantic-frontier-display/1";
const V2:&str="asterion.control.elysium-native-semantic-frontier-display/2";
const RECORD:&str="asterion.control.native-meaning-frontier-clarification/1";
fn lease_roots<'a>(s:&Interaction,r:&'a Value,lease:&str)->Option<(&'a str,&'a str,BTreeSet<String>)>{
 let g=s.evidence.source_packet_generation()?;if r["schema"]!=RECORD||r["actualEphemeralElysiumSourcePacketLease"]!=lease||r["actualEphemeralElysiumContextOnly"]!=true||r["externalEffectsAuthorized"]!=false{return None;}
 let original=r["originalSource"].as_str()?;if let Some(text)=r["actualOriginalSourceText"].as_str(){if r["originalUtteranceSha256"]!=hash(text)||r["actualOriginalSourceOriginOffset"].as_u64().is_none(){return None;}}let prompt=r["actualPromptSource"].as_str().unwrap_or(original);let mut prior=original;let mut roots=BTreeSet::from([original.to_owned()]);
 let steps=r["actualPriorNarrowingSelections"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 for step in steps{let choice=step["actualChoiceSource"].as_str()?;let display=step["actualPriorReviewedDisplaySourceRoot"].as_str()?;
  if choice==prior||choice==original||step["actualPriorPromptSource"]!=prior||step["actualNotFinalSenseSelection"]!=true||!step["actualChoiceText"].as_str().is_some_and(|text|step["actualChoiceTextSha256"]==hash(text))||!display.starts_with("reviewed-elysium-presence:")||!super::super::meaning_context::contextual_owner_source(s,choice)||!roots.insert(choice.to_owned())||!roots.insert(display.to_owned()){return None;}prior=choice;
 }
 if prompt!=prior||!super::super::meaning_context::contextual_owner_source(s,original)||!super::super::meaning_context::contextual_owner_source(s,prompt)||roots.iter().any(|root|!super::super::evidence::packet_source_allowed(lease,g,root)){return None;}Some((original,prompt,roots))
}
fn receipt(s:&Interaction,lease:&str,root:&str,sha:&str,kind:&str,text:&str,facts:&[Fact])->Option<(SourcePin,Value)>{
 if !root.starts_with("reviewed-elysium-presence:")||kind!="typed-observation"||root.rsplit_once(':')?.1!=sha||facts.len()!=1||!super::super::evidence::packet_source_allowed(lease,s.evidence.source_packet_generation()?,root){return None;}
 let f=&facts[0];if f.atom.predicate!="elysium_actual_native_semantic_frontier_displayed"||hash(text)!=sha{return None;}let body=serde_json::from_str::<Value>(text).ok()?;
 if f.id!=format!("{root}:source:fact")||f.epistemic!=Epistemic::Observed||!f.valid.contains(s.time)||f.atom.negative||f.sources.as_slice()!=[root]||f.atom.arguments.as_slice()!=[json!(root),body.clone()]||
 !matches!(body["schema"].as_str(),Some(V1|V2))||body["actualOriginalSourcePacketLease"]!=lease||body["actualDisplayedInForeground"]!=true||body["ownerReadOrUnderstoodEstablished"]!=false||body["actualOwnerSelectionEstablished"]!=false||body["ownerApprovalOrNewExecutionEstablished"]!=false||body["externalEffectsAuthorized"]!=false{return None;}
 let encoded=body["actualNativeFrontierRecordEncoded"].as_str()?;if body["actualNativeFrontierRecordSha256"]!=hash(encoded){return None;}let record=serde_json::from_str::<Value>(encoded).ok()?;let(original,prompt,roots)=lease_roots(s,&record,lease)?;
 if record.get("actualExactClarificationPrompt").is_some()&&!record["actualExactClarificationPrompt"].as_str().is_some_and(|text|!text.trim().is_empty()&&record["actualClarificationTextSha256"]==hash(text)){return None;}
 if body["actualOriginalUtteranceSource"]!=original||body["actualPresentedPromptSha256"]!=record["actualClarificationTextSha256"]||body["actualSourceRoots"]!=json!(roots)||if body["schema"]==V1{prompt!=original||roots.len()!=1}else{prompt==original||body["actualPromptSource"]!=prompt}{return None;}
 Some((SourcePin{root:root.into(),modality:Modality::Screen,sha256:Some(sha.into()),sha256_kind:Some("exact-reviewed-source-receipt".into()),scope_digest:None,original_byte_span:None,original_time_interval_us:None,model_revision:None,receipt_digest:Some(sha.into())},record))
}
fn prior_matches(before:&Value,after:&Value,step:&Value,index:usize)->bool{
 for key in ["schema","originalSource","originalUtteranceSha256","actualOriginalSourceText","actualOriginalSourceOriginOffset","sourceSpan","choiceExpression","actualOriginalSourceForm","actualGraphDigest","actualProjectIdentity","actualOptions","actualAffectedOriginalClauseAnchors","actualEphemeralElysiumSourcePacketLease","actualEphemeralElysiumContextOnly","externalEffectsAuthorized"]{if before[key]!=after[key]{return false;}}
 let old=before["actualPriorNarrowingSelections"].as_array().map(Vec::as_slice).unwrap_or(&[]);let chain=after["actualPriorNarrowingSelections"].as_array().map(Vec::as_slice).unwrap_or(&[]);
 old.len()==index&&chain.get(..index)==Some(old)&&before["actualPromptSource"].as_str().or(before["originalSource"].as_str())==step["actualPriorPromptSource"].as_str()&&before["actualClarificationTextSha256"]==step["actualPriorPromptSha256"]&&before["actualPresentedOptions"]==step["actualPriorPresentedOptions"]&&before["actualRemainingSenseIds"]==step["actualPriorRemainingSenseIds"]
}
pub(super) fn verified(s:&Interaction,record:&Value)->Option<SourcePin>{
 let lease=super::super::meaning_context::ephemeral_elysium_context(s)?;let (original,prompt,_)=lease_roots(s,record,lease)?;if original==s.source||prompt==s.source{return None;}
 let mut exact=None;for(root,sha,kind,text,facts)in s.evidence.original_elysium_presence_sources(){
  // Cheap source-role and prompt pin screening avoids decoding the entire
  // historical foreground receipt inventory on every ordinary selection.
  if !facts.first().is_some_and(|f|f.atom.predicate=="elysium_actual_native_semantic_frontier_displayed"&&f.atom.arguments.get(1).is_some_and(|b|b["actualOriginalUtteranceSource"]==original&&b["actualPresentedPromptSha256"]==record["actualClarificationTextSha256"])){continue;}
  let Some((pin,actual))=receipt(s,lease,root,sha,kind,text,facts)else{continue;};if actual==*record{if exact.is_some(){return None;}exact=Some(pin);}
 }
 let pin=exact?;for(index,step)in record["actualPriorNarrowingSelections"].as_array().into_iter().flatten().enumerate(){let root=step["actualPriorReviewedDisplaySourceRoot"].as_str()?;
  let mut sources=s.evidence.original_elysium_presence_sources().filter(|(candidate,..)|*candidate==root);let(r,sha,kind,text,facts)=sources.next()?;if sources.next().is_some(){return None;}let(_,before)=receipt(s,lease,r,sha,kind,text,facts)?;if !prior_matches(&before,record,step,index){return None;}
 }
 Some(pin)
}
