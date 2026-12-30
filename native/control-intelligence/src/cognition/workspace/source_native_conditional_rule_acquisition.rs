//! Read a complete original conditional as a conditional, not as the
//! detached consequent of a visual/document statement. Reuse the ordinary
//! source interpreter and current exact selected-text authority; a clipped
//! scene cue cannot supply an exact source rule. Other visual recognition
//! proposals remain conditional source interpretations, not world truth.
use super::*;

struct Candidate<'a>{id:String,occurrence:&'a Occurrence,text:&'a str,refs:Vec<SourceRef>,exact_selected:bool,recognition:bool,source_authority:String,receipt:Option<&'a Value>,rank:usize}
fn hash(text:&str)->String{asterion_store::persistence::hash(text.as_bytes())}
fn exact_selected_text<'a>(o:&Occurrence,docs:&BTreeMap<(&str,&str,&str),&'a str>)->Option<(&'a str,SourceRef)>{
 let Scope::Artifact{root,pin,..}=&o.scope else{return None};let mut rows=BTreeMap::new();
 for r in &o.source_facts{let SourceRef::SelectedArtifactSpan{source_root,source_artifact_sha256,source_byte_span_digest,source_byte_span:[lo,hi],source_selected_scope_digest}=r else{continue};if source_root!=root||source_artifact_sha256!=pin{continue;}let Some(source)=docs.get(&(source_root.as_str(),source_artifact_sha256.as_str(),source_selected_scope_digest.as_str()))else{continue};let source=*source;let(Ok(a),Ok(b))=(usize::try_from(*lo),usize::try_from(*hi))else{continue};let Some(t)=source.get(a..b)else{continue};if t.is_empty()||hash(t)!=*source_byte_span_digest{continue;}rows.insert(r.clone(),t);}
 if rows.len()!=1{return None;}let(r,t)=rows.into_iter().next()?;Some((t,r))
}
fn qualified_receipt(r:&Value,text:&str,root:&str,model:&str)->bool{
 r["meaning"]["act"]=="rule"&&r["actualSource"].as_str()==Some(root)&&r["actualOriginalConditionalNativeModelIdentity"].as_str()==Some(model)&&r["actualOriginalConditionalSourceTextSha256"].as_str()==Some(hash(text).as_str())&&r["actualCompleteOriginalSourceConditionalRuleCoverage"]==true&&r["actualOriginalSourceConditionalRuleRangeRestricted"]==true&&r["actualOriginalConditionalStructuralAdmission"]["completeSourceCoverage"]==true&&r["actualOriginalConditionalStructuralAdmission"]["rangeRestricted"]==true&&r["sourceTruthIndependentlyEstablished"]==false
}
fn original_receipt<'a>(o:&'a Occurrence,text:&str,model:&str)->Option<&'a Value>{
 let mut qualified=o.source_attributes.iter().filter(|a|a["actualSourceConditionalRuleNotAssertedAsObservedTruth"]==true).filter_map(|a|a.get("actualOriginalNativeConditionalSourceRuleReceipt")).filter(|r|qualified_receipt(r,text,&o.source_root,model));let first=qualified.next()?;qualified.all(|r|r["meaning"]==first["meaning"]).then_some(first)
}
fn make_rule(id:&str,m:&Value,refs:&[SourceRef])->Option<Rule>{
 if m["act"]!="rule"{return None;}let premises=serde_json::from_value::<Vec<Atom>>(m["premises"].clone()).ok()?;let conclusion=serde_json::from_value::<Atom>(m["conclusion"].clone()).ok()?;if premises.is_empty(){return None;}
 let rule=Rule{id:format!("conditional-reviewed-source-rule:{id}"),premises,conclusion,sources:roots(refs),epistemic:Epistemic::Hypothesis};(crate::cognition::semantic::validate_rule(&rule).is_ok()&&!rule.sources.is_empty()).then_some(rule)
}
pub(super) fn acquire(s:&Interaction,scene:&Scene,objective:&str,prior_goal_atoms:&[Atom],grant:&Value,c:&AtomicBool)->Result<Vec<SourceRule>,String>{
 let q=terms0(objective);let prior_q=prior_goal_atoms.iter().flat_map(|a|terms0(&a.predicate.replace('_'," ")).into_iter().chain(a.arguments.iter().filter_map(Value::as_str).flat_map(terms0))).collect::<BTreeSet<_>>();
 let rank=|text:&str|{let terms=terms0(text);terms.intersection(&q).count().saturating_mul(2).saturating_add(terms.intersection(&prior_q).count())};
 let work=grant["work"].as_u64().unwrap_or(10000);let mut remaining=work/6;let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let model=fingerprint(&s.model);let mut bytes=0u64;let mut candidates=BTreeMap::<String,Candidate>::new();
 let documents=s.evidence.explanatory_document_refs()?;let docs=documents.iter().map(|(r,p,d,t)|((*r,*p,d.as_str()),*t)).collect::<BTreeMap<_,_>>();
 for o in scene.occurrences.values(){stop(c)?;
  if let Some((text,reference))=exact_selected_text(o,&docs){if text.len()<12||token(text).len()<4{continue;}
   // An exact selected full statement can supersede an earlier clipped
   // presentation of that same source span without duplicate rule copies.
   let refs=vec![reference];let id=fingerprint(&(&o.source_root,&refs,hash(text),"exact-selected-original-source-conditional"));
   let receipt=original_receipt(o,text,&model);let r=rank(text);let item=Candidate{id:id.clone(),occurrence:o,text,refs,exact_selected:true,recognition:false,source_authority:"exact-selected-original-source-conditional".into(),receipt,rank:r};
   if candidates.get(&id).is_none_or(|old|old.receipt.is_none()&&receipt.is_some()){candidates.insert(id,item);}continue;
  }
  // An artifact-scope cue lacking the complete current byte witness may
  // not be parsed as if it were the original selected document.
  if matches!(&o.scope,Scope::Artifact{..}){continue;}
  for cue in &o.source_cues{let text=cue.text.trim();let recognition=cue.authority.contains("ocr-hypothesis")||cue.authority=="native-source-recording-visual-text-recognition-hypothesis";if !(cue.authority=="original-document-text-geometry"||cue.authority=="attributed-original-document-text"||recognition)||text.len()<12||token(text).len()<4||cue.source_facts.is_empty(){continue;}
   let id=fingerprint(&(&o.source_root,&cue.source_facts,hash(text),&cue.authority));let r=rank(text);candidates.entry(id.clone()).or_insert_with(||Candidate{id,occurrence:o,text:text.into(),refs:cue.source_facts.clone(),exact_selected:false,recognition,source_authority:cue.authority.clone(),receipt:None,rank:r});
  }
 }
 let mut candidates=candidates.into_values().collect::<Vec<_>>();candidates.sort_by_key(|r|std::cmp::Reverse((r.receipt.is_some(),r.rank,r.exact_selected)));let mut out=Vec::new();let cache=&s.discourse[KEY]["actualTypedSourceRuleReferences"];
 for candidate in candidates{stop(c)?;let Candidate{id,occurrence:o,text,refs,exact_selected,recognition,source_authority,receipt,rank:_}=candidate;let text_pin=hash(&text);
  if let Some(old)=cache.as_array().into_iter().flatten().find(|r|r["actualSourceRuleCandidateKey"].as_str()==Some(id.as_str())&&r["actualNativeLanguageModelIdentity"].as_str()==Some(model.as_str())&&r["actualSourceTextDigest"].as_str()==Some(text_pin.as_str())&&r["actualSourceFactReferences"]==json!(refs)&&r["actualOriginalSourceScope"]==json!(o.scope)&&r["actualExactCurrentRuleMeaningDigest"].as_str()==Some(fingerprint(&r["actualConditionalNativeRule"]).as_str())){
   if let Ok(rule)=serde_json::from_value::<Rule>(old["actualConditionalNativeRule"].clone()){if rule.sources==roots(&refs)&&rule.epistemic==Epistemic::Hypothesis&&crate::cognition::semantic::validate_rule(&rule).is_ok(){let mut proof=old.clone();if exact_selected{proof["actualOriginalConditionalOperandInventory"]=super::super::super::source_unified_artifact_scene::original_conditional_rule_operands::inventory(&old["actualOriginalConditionalStructuralRuleReceipt"],text).unwrap_or(Value::Null);}out.push(SourceRule{rule,proof});continue;}}
  }
  let reading=if let Some(row)=receipt{Some(row.clone())}else{
   let estimated=(text.chars().count()as u64).saturating_mul(16).saturating_add(128);let cached=crate::cognition::workspace::cached_original_document_reading(&text,&o.source_root,&s.model,memory);
   if let Some(row)=cached{row}else if remaining>=estimated{remaining-=estimated;match crate::cognition::workspace::document_open_reading(&text,&o.source_root,&s.model,None,false,memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>None}}else{None}
  };
  let mut native=reading.filter(|r|qualified_receipt(r,&text,&o.source_root,&model));
  if native.is_none()&&!exact_selected&&remaining>0{
   // Keep the earlier generic original-image source rule proposals, but
   // never promote their clipped/recognized text to exact source coverage.
   let budget=remaining.min((text.len()as u64).saturating_mul(16).saturating_add(256));remaining-=budget;
   let local=json!({"model":s.model,"text":text,"language":s.language,"grant":{"work":budget,"memoryBytes":memory},"compoundComprehension":false});let result=match crate::cognition::language::parse(&local,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>continue};
   if result["state"]=="understood"&&result["interpretations"].as_array().is_some_and(|r|!r.is_empty()&&r.iter().all(|x|x["meaning"]==r[0]["meaning"])){native=Some(json!({"meaning":result["interpretations"][0]["meaning"],"actualLegacySourceRuleRecognitionProposalOnly":true}));}
  }
  let Some(native)=native else{continue};let Some(rule)=make_rule(&id,&native["meaning"],&refs)else{continue};let model_revision=s.model["revision"].as_str().unwrap_or("");
  let operand_inventory=if exact_selected{super::super::super::source_unified_artifact_scene::original_conditional_rule_operands::inventory(&native,text).unwrap_or(Value::Null)}else{Value::Null};let proof=json!({"actualOriginalConditionalOperandInventory":operand_inventory,"actualSourceRuleCandidateKey":id,"actualNativeLanguageModelRevision":model_revision,"actualNativeLanguageModelIdentity":model,"actualOriginalSourceOccurrence":o.id,"actualOriginalSourceScope":o.scope,"actualSourceTextDigest":text_pin,"actualSourceFactReferences":refs,"actualOriginalRuleSourceAuthority":source_authority,"actualOriginalRuleTextByteCoverageRevalidated":exact_selected,"actualOriginalRuleSourceRecognitionCandidate":recognition,"actualOriginalConditionalStructuralRuleReceipt":native,"actualConditionalNativeRule":rule,"actualExactCurrentRuleMeaningDigest":fingerprint(&json!(rule)),"conditionalNativeRuleRequiresAllOriginalAntecedents":true,"sourceRuleNotUnconditionalConsequent":true,"sourceTextNotOwnerCommandOrObservedTruth":true});
  let size=crate::cognition::engineering::resident_bytes(&proof).unwrap_or(u64::MAX);if bytes.saturating_add(size)>memory/8{continue;}bytes+=size;out.push(SourceRule{rule,proof});
 }
 Ok(out)
}
