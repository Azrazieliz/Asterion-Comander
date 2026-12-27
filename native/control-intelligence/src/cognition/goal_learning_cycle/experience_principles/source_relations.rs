//! Normalize actual observed pair records into a common directed relation
//! graph. Endpoint identities are transient exact values, never names or
//! predictions invented by the learner. Incomplete evidence is explicit.
use super::*;
#[derive(Clone)]
pub(super) struct Projection { pub source:String,pub pin:String,pub scope:Value,pub domain:&'static str,pub path:String,pub first_role:String,pub second_role:String,pub(super) pairs:Vec<(String,String)>,unresolved:usize,contrary:usize,pub witness_pins:BTreeSet<String>,conditional:bool }
fn vkey(v:&Value)->Option<String>{(!v.is_null()).then(||v.to_string())}
fn available(row:&Value,path:&str)->bool{row.get("selectedPointers").is_none_or(|a|a.as_array().is_some_and(|p|p.iter().filter_map(Value::as_str).any(|p|p.is_empty()||path==p||path.strip_prefix(p).is_some_and(|s|s.starts_with('/')))))}
fn projection(row:&Value,domain:&'static str,path:&str,pairs:Vec<(String,String)>,unresolved:usize,contrary:usize,conditional:bool)->Option<Projection>{
 if pairs.len()<3||!available(row,path){return None;}
 Some(Projection{source:row["sourceId"].as_str()?.into(),pin:row["sourceSha256"].as_str()?.into(),scope:row["sourceScopeDigest"].clone(),domain,path:path.into(),first_role:String::new(),second_role:String::new(),pairs,unresolved,contrary,conditional,witness_pins:std::iter::once(row["sourceSha256"].as_str()?.to_owned()).chain(row["originalIndependentWitnessSha256s"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)).collect()})
}
fn software(row:&Value,doc:&Value,out:&mut Vec<Projection>){
 // Actual paired worker receipts have independently observed input/output
 // values, plus an independently assessed match indicator, not expected data.
 if row["sourceKind"]!="reviewed-actual-source-experience"||row["actualPairedWorkerExecutionEvidenceRevalidated"]!=true||row["independentOutcomeEvidenceEstablished"]!=true{return;}
 let path="/actualOriginalObservedRecords";let Some(rows)=doc.pointer(path).and_then(Value::as_array)else{return;};let mut groups=BTreeMap::<String,(Vec<(String,String)>,usize)>::new();
 for r in rows.iter().take(4096){let(Some(a),Some(b),Some(pass),Some(role))=(vkey(&r["actualOriginalInput"]),vkey(&r["actualObservedOutput"]),r["actualMatchedIndependentOriginalOutcome"].as_bool(),vkey(&r["actualObservedOriginalPublicRole"]))else{continue;};let g=groups.entry(role).or_default();g.0.push((a,b));g.1+=usize::from(!pass);}
 // Do not mix entry declarations: each graph concerns the same observed role.
 for (_, (pairs,contrary)) in groups{if let Some(mut p)=projection(row,"source-execution",path,pairs,0,contrary,false){p.first_role="/actualOriginalInput".into();p.second_role="/actualObservedOutput".into();out.push(p);}}
}
/// Native pure source execution receipts are another exact evidence codec.
/// Keep actual and independently specified expected values as observed pair
/// operands regardless of their JSON shape. The native learner still tests
/// the relation rather than treating a reported match flag as an oracle.
fn native_source_receipt(row:&Value,doc:&Value,out:&mut Vec<Projection>){
 if row["sourceKind"]!="reviewed-original-document"||doc["externalEffectsAuthorized"]!=false{return;}
 let (domain,path,actual_field)=match doc["schema"].as_str(){
  Some("asterion.control.repository-differential-semantic-repair/1") if doc["actualPublicSourceExecution"]==true&&doc["referenceSourceTextReusedInCandidate"]==false=>("native-differential-source-execution","/independentPublicObservationsAfterFreeze","candidate"),
  Some("asterion.control.documented-repository-objective-repair/1") if doc["actualPublicSourceExecution"]==true&&doc["referenceSourceTextReusedInCandidate"]==false&&doc["independentOriginalAuthoredQualificationEstablished"]==true=>("native-document-derived-source-execution","/freshDocumentDerivedObservationsAfterFreeze","candidate"),
  Some("asterion.control.invented-source-system/1") if doc["complete"]==true=>("native-composed-system-execution","/independentFrozenObjectiveEvaluation","actual"),_=>return};
 let Some(rows)=doc.pointer(path).and_then(Value::as_array).filter(|r|r.len()<=4096)else{return;};if !available(row,path){return;}
 let mut pairs=Vec::new();let mut unresolved=0usize;let mut contrary=0usize;let mut witnesses=BTreeSet::<String>::new();
 for r in rows{let (Some(actual),Some(expected),Some(reported))=(r.get(actual_field),r.get("expected"),r["matched"].as_bool())else{unresolved+=1;continue;};
  if r.get("input").is_none(){unresolved+=1;continue;}if domain=="native-composed-system-execution"&&(r["sourceSha256"].as_str().is_none_or(|s|s.len()!=64||!s.bytes().all(|b|b.is_ascii_hexdigit()))||!r["executionReceipt"].is_object()){unresolved+=1;continue;}
  // Match flags must agree with the recorded operands; no favorable flag can
  // erase an actual counterexample or qualify missing input/output evidence.
  if reported!=(actual==expected){unresolved+=1;continue;}contrary+=usize::from(!reported);pairs.push((expected.to_string(),actual.to_string()));
  if let Some(h)=r["sourceSha256"].as_str().filter(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())){witnesses.insert(h.into());}
 }
 for e in doc["actualSourceTransaction"]["sourceEdits"].as_array().into_iter().flatten(){for(name,content)in [("beforeSha256","beforeSource"),("afterSha256","afterSource")]{if let(Some(h),Some(raw))=(e[name].as_str(),e[content].as_str()){if sha(raw)==h{witnesses.insert(h.into());}else{return;}}else if let Some(h)=e[name].as_str().filter(|s|s.len()==64&&s.bytes().all(|b|b.is_ascii_hexdigit())){witnesses.insert(h.into());}}}
 if let Some(mut p)=projection(row,domain,path,pairs,unresolved,contrary,false){p.first_role="/expected".into();p.second_role=format!("/{actual_field}");p.witness_pins.extend(witnesses);out.push(p);}
}
fn perception(row:&Value,doc:&Value,out:&mut Vec<Projection>){
 if row["sourceKind"]!="reviewed-original-visual-observation"||doc["schema"]!="asterion.control.original-source-visibility-photometric-context/1"||doc["unseenContentPhysicalIdentityMaterialOrChangeCauseEstablished"]!=false{return;}
 let path="/actualReciprocalSourcePatchWitnesses";let Some(rows)=doc.pointer(path).and_then(Value::as_array)else{return;};let mut pairs=Vec::new();for r in rows.iter().take(1600){if r["nativeReciprocalCycleResidualPixels"].as_f64().is_none_or(|n|!n.is_finite()||n<0.||n>3.5){continue;}let (Some(a),Some(b))=(vkey(&r["earlierOriginalPixelCenter"]),vkey(&r["laterOriginalPixelCenter"]))else{continue;};pairs.push((a,b));}
 let unresolved=doc["actualUnresolvedSourceStructurePatchCandidates"].as_array().map_or(0,Vec::len)+rows.len().saturating_sub(pairs.len());
 if let Some(mut p)=projection(row,"perceptual-source-correspondence",path,pairs,unresolved,0,true){p.first_role="/earlierOriginalPixelCenter".into();p.second_role="/laterOriginalPixelCenter".into();for name in ["originalEarlierRasterSha256","originalLaterRasterSha256"]{if let Some(h)=doc[name].as_str(){p.witness_pins.insert(h.into());}}out.push(p);}
}
fn document(row:&Value,doc:&Value,out:&mut Vec<Projection>){
 if row["sourceKind"]!="reviewed-original-visual-observation"||doc["schema"]!="asterion.control.original-document-multimodal-panel-context/1"||doc["sourceFigureOrCaptionMeaningEstablished"]!=false{return;}
 let path="/nativeOriginalDocumentFigureReferenceGraph/actualBoundedReferenceMentionReceipts";let Some(rows)=doc.pointer(path).and_then(Value::as_array)else{return;};let mut pairs=Vec::new();let mut unresolved=0usize;
 for r in rows.iter().take(360){let (Some(family),Some(label))=(r["sourceReferenceFamily"].as_str(),r["sourceReferenceLabel"].as_str())else{unresolved+=1;continue;};let key=json!([family,label]).to_string();let mut found=false;for t in r["conditionalOriginalVisualTargetCandidates"].as_array().into_iter().flatten(){if t["exactSourceLabelFamilyMatch"]!=true{continue;}if let(Some(page),Some(panel))=(t["actualTargetPage"].as_u64(),t["actualTargetPanelCandidateId"].as_u64()){pairs.push((key.clone(),json!([page,panel]).to_string()));found=true;}}if !found{unresolved+=1;}}
 if let Some(mut p)=projection(row,"document-text-visual-reference",path,pairs,unresolved,0,true){p.first_role="/sourceReferenceLabel".into();p.second_role="/conditionalOriginalVisualTargetCandidates".into();if let Some(h)=doc["originalDocumentSha256"].as_str(){p.witness_pins.insert(h.into());}out.push(p);}
}
fn language(row:&Value,doc:&Value,out:&mut Vec<Projection>){
 if doc["schema"]!="asterion.control.parallel-role-lexical-acquisition/1"||doc["originalDocumentDisjoint"]!=true||doc["fitFrozenBeforeHeldout"]!=true||doc["heldoutParametersUpdated"]!=false||doc["semanticTruthQualified"]!=false{return;}
 let path="/correspondences";let Some(rows)=doc.pointer(path).and_then(Value::as_array)else{return;};let(mut pairs,mut unresolved,mut contrary)=(Vec::new(),0usize,0usize);
 for r in rows.iter().take(4096){let positives=r["heldoutSupport"].as_u64().unwrap_or(0);let alternatives=r["heldoutAlternativeSupport"].as_u64().unwrap_or(0);if positives==0&&alternatives==0{unresolved+=1;continue;}contrary=contrary.saturating_add(alternatives.min(1_000_000) as usize);
  if positives>0{let a=json!([r["sourceLemma"],r["sourcePartOfSpeech"]]);let b=json!([r["targetLemma"],r["targetPartOfSpeech"]]);if a.as_array().is_some_and(|a|a.iter().all(Value::is_string))&&b.as_array().is_some_and(|a|a.iter().all(Value::is_string)){pairs.push((a.to_string(),b.to_string()));}}
 }
 // This receipt exposes selected lexical correspondence candidates, not all
 // aligned pairs; alternative witness counts must not disappear.
 if let Some(mut p)=projection(row,"original-language-role-correspondence",path,pairs,unresolved,contrary,true){p.first_role="/sourceLemma".into();p.second_role="/targetLemma".into();for name in ["sourceOriginalSha256","targetOriginalSha256"]{if let Some(h)=doc[name].as_str(){p.witness_pins.insert(h.into());}}out.push(p);}
}
pub(super) fn project(q:&Value,ids:&BTreeSet<String>,c:&AtomicBool)->R<Vec<Projection>>{let mut out=Vec::new();for row in q["sourceObservations"].as_array().into_iter().flatten(){stop(c)?;if !row["sourceId"].as_str().is_some_and(|id|ids.contains(id))||row["originalSourceSelected"]!=true||row["externalEffectsAuthorized"]!=false||row["providerReportedOnly"]==true||row["sourceKind"]=="reviewed-partner-outcome-observation"{continue;}
 let raw=st(row,"sourceJson")?;if row["sourceSha256"]!=sha(raw){return Err("E_INTEGRITY: original projected relation source changed".into());}let doc:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: original projected relation source")?;software(row,&doc,&mut out);native_source_receipt(row,&doc,&mut out);perception(row,&doc,&mut out);document(row,&doc,&mut out);language(row,&doc,&mut out);if out.len()>64{return Err("E_RESOURCE: relation projection extent".into());}}
 Ok(out)}
pub(super) fn assess(p:&Projection,relation:&str)->Value{let mut forward=BTreeMap::<&str,BTreeSet<&str>>::new();let mut reverse=BTreeMap::<&str,BTreeSet<&str>>::new();for(a,b)in &p.pairs{forward.entry(a).or_default().insert(b);reverse.entry(b).or_default().insert(a);}
 let forward_conflicts=forward.values().filter(|v|v.len()>1).count();let reverse_conflicts=reverse.values().filter(|v|v.len()>1).count();let identity_conflicts=p.pairs.iter().filter(|(a,b)|a!=b).count();let conflicts=match relation{"forward-functional"=>forward_conflicts,"inverse-functional"=>reverse_conflicts,"reversible-functional"=>forward_conflicts+reverse_conflicts,"paired-value-identity"=>identity_conflicts,_=>usize::MAX};
 let status=if conflicts>0||p.contrary>0{"contradicted-on-observed-pairs"}else if forward.len()<2||reverse.len()<2||p.unresolved>0{"incomplete-observed-pairs"}else{"supported-on-observed-pairs"};
 json!({"sourceId":p.source,"sourceSha256":p.pin,"sourceScopeDigest":p.scope,"originalIndependentWitnessSha256s":p.witness_pins,"sourceDomain":p.domain,"originalObservationCollection":p.path,"originalFirstRolePointer":p.first_role,"originalSecondRolePointer":p.second_role,"pairCount":p.pairs.len(),"distinctFirstRoles":forward.len(),"distinctSecondRoles":reverse.len(),"forwardConflictingRoles":forward_conflicts,"inverseConflictingRoles":reverse_conflicts,"actualValueIdentityContradictions":identity_conflicts,"unresolvedOriginalWitnessCount":p.unresolved,"contraryOriginalWitnessCount":p.contrary,"state":status,"conditionalSourceCorrespondenceOnly":p.conditional,"identityOrCausalOrSemanticTruthEstablished":false})}
pub(super) const RELATIONS:[&str;4]=["forward-functional","inverse-functional","reversible-functional","paired-value-identity"];
pub(super) fn study(fit:&[Projection],heldout:&[Projection])->Vec<Value>{let mut out=Vec::new();for relation in RELATIONS{let mut train=Vec::new();let mut roots=BTreeSet::<String>::new();let mut domains=BTreeSet::new();
 let grouped=|rows:&[Projection]|{let mut counts=BTreeMap::<String,usize>::new();for p in rows{*counts.entry(p.pin.clone()).or_default()+=1;}counts};let fit_counts=grouped(fit);let heldout_counts=grouped(heldout);
 for p in fit{if !roots.is_disjoint(&p.witness_pins)||fit_counts[&p.pin]!=1{continue;}let e=assess(p,relation);if e["state"]=="supported-on-observed-pairs"{roots.extend(p.witness_pins.clone());domains.insert(p.domain);train.push(e);}}
 if train.len()<2||domains.len()<2||fit.iter().any(|p|assess(p,relation)["state"]=="contradicted-on-observed-pairs"){continue;}
 let mut fresh=Vec::new();for p in heldout{if roots.is_disjoint(&p.witness_pins){roots.extend(p.witness_pins.clone());if heldout_counts[&p.pin]!=1{fresh.push(json!({"sourceId":p.source,"sourceSha256":p.pin,"sourceScopeDigest":p.scope,"state":"ambiguous-original-relation-projection","competingProjectionCount":heldout_counts[&p.pin]}));}else{fresh.push(assess(p,relation));}}}
 let passed=!fresh.is_empty()&&fresh.iter().all(|e|e["state"]=="supported-on-observed-pairs");out.push(json!({"relation":relation,"firstStructuralRole":"actual-source-relation-origin","secondStructuralRole":"actual-source-relation-counterpart","fitEvidence":train,"freshActualEvidence":fresh,"freshActualEvaluationPassed":passed,"fitSourceDomainCount":domains.len(),"state":if passed{"source-disjoint-cross-domain-observed-relation"}else if fresh.is_empty(){"fresh-source-correspondence-unresolved"}else{"fresh-outcome-rejected"},"historicalValuesReused":false}));}
 out}

#[cfg(test)]
mod tests{use super::*;
 fn source(id:&str,kind:&str,body:Value)->Value{let raw=body.to_string();json!({"sourceId":id,"sourceKind":kind,"sourceJson":raw,"sourceSha256":sha(&raw),"sourceScopeDigest":sha(id),"originalSourceSelected":true,"externalEffectsAuthorized":false,"actualPairedWorkerExecutionEvidenceRevalidated":true,"independentOutcomeEvidenceEstablished":true})}
 #[test]fn software_and_visual_graphs_transfer_to_actual_document_reference(){
 let software=source("code","reviewed-actual-source-experience",json!({"actualOriginalObservedRecords":(0..4).map(|i|json!({"actualOriginalInput":i,"actualObservedOutput":i+1,"actualMatchedIndependentOriginalOutcome":true,"actualObservedOriginalPublicRole":"entry"})).collect::<Vec<_>>()}));
 let vision=source("vision","reviewed-original-visual-observation",json!({"schema":"asterion.control.original-source-visibility-photometric-context/1","unseenContentPhysicalIdentityMaterialOrChangeCauseEstablished":false,"actualReciprocalSourcePatchWitnesses":(0..4).map(|i|json!({"earlierOriginalPixelCenter":[i,1],"laterOriginalPixelCenter":[i+1,2],"nativeReciprocalCycleResidualPixels":0.2})).collect::<Vec<_>>(),"actualUnresolvedSourceStructurePatchCandidates":[]}));
 let doc=source("document","reviewed-original-visual-observation",json!({"schema":"asterion.control.original-document-multimodal-panel-context/1","sourceFigureOrCaptionMeaningEstablished":false,"nativeOriginalDocumentFigureReferenceGraph":{"actualBoundedReferenceMentionReceipts":(0..4).map(|i|json!({"sourceReferenceFamily":"figure","sourceReferenceLabel":i.to_string(),"conditionalOriginalVisualTargetCandidates":[{"actualTargetPage":i,"actualTargetPanelCandidateId":1,"exactSourceLabelFamilyMatch":true}]})).collect::<Vec<_>>()}}));
 let q=json!({"sourceObservations":[software,vision,doc]});let c=AtomicBool::new(false);let f=BTreeSet::from(["code".into(),"vision".into()]);let h=BTreeSet::from(["document".into()]);let observed=study(&project(&q,&f,&c).unwrap(),&project(&q,&h,&c).unwrap());
 assert!(observed.iter().any(|r|r["relation"]=="reversible-functional"&&r["freshActualEvaluationPassed"]==true&&r["freshActualEvidence"][0]["identityOrCausalOrSemanticTruthEstablished"]==false));
 }
}
