//! Join replayed conditional conclusions to original direct statements;
//! opposition may occur across a derivation and a source without either
//! document containing both assertions. This never promotes a statement
//! to truth, decides the trustworthy source, or issues instructions.
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};
fn string<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_EVIDENCE: original research synthesis {k}"))}
fn key(a:&Value)->Result<String,String>{
 let p=string(a,"predicate")?;let args=a["arguments"].as_array().ok_or("E_TYPE: research relation arguments")?;if !a["negative"].is_boolean(){return Err("E_TYPE: research relation polarity".into());}
 serde_json::to_string(&(p,args)).map_err(|e|e.to_string())
}
fn rootset(v:&Value)->BTreeSet<&str>{v["originalSupports"].as_array().into_iter().flatten().filter_map(|s|s["sourceRoot"].as_str()).collect()}
fn words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|s|!s.is_empty()).map(str::to_lowercase).collect()}
fn mentions(text:&[String],phrase:&str)->bool{let tokens=words(phrase);!tokens.is_empty()&&text.windows(tokens.len()).any(|s|s==tokens)}
pub(super) fn reconcile(objective:&str,proof:&Value,claims:&[Value],sources:&[Value])->Result<Value,String>{
 let conclusions=proof["crossSourceDerivations"].as_array().ok_or("E_TYPE: validated conditional proof results")?;
 if !conclusions.is_empty()&&(proof["independentlyReplayed"]!=true||proof["sourceTruthIndependentlyEstablished"]!=false||proof["externalEffectsAuthorized"]!=false){return Err("E_EVIDENCE: independent conditional derivation required".into());}
 let source=sources.iter().map(|r|Ok((string(r,"sourceRoot")?,string(r,"url")?))).collect::<Result<BTreeMap<_,_>,String>>()?;let source_content=sources.iter().map(|r|Ok((string(r,"sourceRoot")?,string(r,"sourceSha256")?))).collect::<Result<BTreeMap<_,_>,String>>()?;
 let mut derived=BTreeMap::<String,Vec<&Value>>::new();for d in conclusions{derived.entry(key(&d["conditionalConclusion"])?).or_default().push(d);}
 let mut direct=BTreeMap::<String,Vec<&Value>>::new();for c in claims{let k=key(&c["atom"])?;if derived.contains_key(&k){direct.entry(k).or_default().push(c);}}
 let topic=words(objective);let mut findings=Vec::new();for (k,derivations) in derived{
  let a=&derivations[0]["conditionalConclusion"];let original=direct.get(&k).map(Vec::as_slice).unwrap_or_default();
  let dp=derivations.iter().any(|d|d["conditionalConclusion"]["negative"]==false);let dn=derivations.iter().any(|d|d["conditionalConclusion"]["negative"]==true);
  let sp=original.iter().any(|c|c["atom"]["negative"]==false);let sn=original.iter().any(|c|c["atom"]["negative"]==true);
  let premise_roots=derivations.iter().flat_map(|d|rootset(d)).collect::<BTreeSet<_>>();
  let direct_origins=original.iter().filter_map(|r|r["sourceRoot"].as_str()).collect::<BTreeSet<_>>();
  let referenced_args=a["arguments"].as_array().unwrap().iter().filter_map(Value::as_str).filter(|s|mentions(&topic,s)).collect::<BTreeSet<_>>();
  let disputed=(dp&&sn)||(dn&&sp);let proof_conflict=dp&&dn;
  let policy=if disputed{"direct-source-opposes-conditional-derivation"}else if proof_conflict{"conditional-derivations-oppose-one-another"}else if (dp&&sp)||(dn&&sn){"direct-source-and-derivation-agree-in-polarity"}else{"derivation-only-no-direct-statement"};
  let traces=derivations.iter().map(|d|{let mut evidence=Vec::new();for w in d["originalSupports"].as_array().ok_or("E_TYPE: native conditional supports")?{let root=string(w,"sourceRoot")?;let url=source.get(root).ok_or("E_SCOPE: original proof source unavailable")?;evidence.push(json!({"sourceRoot":root,"url":url,"originalSpan":w["originalSpan"],"sourceSpan":w["sourceSpan"],"leaf":w["leaf"],"kind":w["kind"],"receiptSha256":w["receiptSha256"]}));}Ok(json!({"belief":d["belief"],"negative":d["conditionalConclusion"]["negative"],"originalSupports":evidence}))}).collect::<Result<Vec<_>,String>>()?;
  let cites=original.iter().map(|c|{let root=string(c,"sourceRoot")?;let url=source.get(root).ok_or("E_EVIDENCE: original direct source unavailable")?;if c["url"]!=**url{return Err("E_INTEGRITY: original direct citation source mismatch".to_owned());}Ok(json!({"sourceRoot":root,"url":url,"fact":c["factId"],"negative":c["atom"]["negative"],"originalSpan":c["originalSpan"],"sourceSpan":c["sourceSpan"],"receiptSha256":c["sourceReceiptSha256"]}))}).collect::<Result<Vec<_>,String>>()?;
  // Alternate proofs sharing the same original document bytes do not
  // count as independent evidence merely because their URL/root differs.
  // Retain every original witness of both polarities and separate exact
  // byte-distinct proof support from any real-world independence claim.
  let cohort=|roots:BTreeSet<&str>|->Vec<String>{roots.into_iter().filter_map(|root|source_content.get(root).map(|p|(*p).to_owned())).collect::<BTreeSet<_>>().into_iter().collect()};
  let mut support_sets=BTreeMap::<(bool,Vec<String>),Vec<Value>>::new();for d in &derivations{let negative=d["conditionalConclusion"]["negative"].as_bool().unwrap_or(false);let roots=cohort(rootset(d));support_sets.entry((negative,roots)).or_default().push(d["belief"].clone());}
  let direct_sets=original.iter().filter_map(|r|Some((r["atom"]["negative"].as_bool()?,source_content.get(r["sourceRoot"].as_str()?)?.to_string()))).collect::<BTreeSet<_>>();
  let mut positive_paths=Vec::<BTreeSet<String>>::new();let mut negative_paths=Vec::<BTreeSet<String>>::new();for ((negative,contents),_) in &support_sets{let path=contents.iter().cloned().collect();if *negative{negative_paths.push(path);}else{positive_paths.push(path);}}for (negative,pin) in &direct_sets{let path=BTreeSet::from([pin.clone()]);if *negative{negative_paths.push(path);}else{positive_paths.push(path);}}
  let dependency=|paths:&[BTreeSet<String>],opposite:&[BTreeSet<String>]|{let common=control_semantic_core::source_dependency::common_witnesses(paths);let surviving=common.iter().map(|pin|json!({"exactOriginalContentSha256":pin,"everyAdmittedSamePolarityProofUsesThisContent":true,"opposingProofsNotUsingThisExactContent":opposite.iter().filter(|p|!p.contains(pin)).count()})).collect::<Vec<_>>();json!({"actualAdmittedProofAlternativeCount":paths.len(),"actualCommonContentWitnessDependencies":surviving,"sourceDependencyNotPhysicalCauseOrSourceTruth":true})};
  let logical_dependency=json!({"supporting":dependency(&positive_paths,&negative_paths),"opposing":dependency(&negative_paths,&positive_paths)});
  let relation_cohorts=support_sets.into_iter().map(|((negative,contents),beliefs)|{let mut outside=BTreeSet::new();for (other,pin) in &direct_sets{if !contents.contains(pin){outside.insert((*other,pin.clone()));}}json!({"negative":negative,"actualOriginalProofSourceContentCohort":contents,"actualOriginalConditionalBeliefs":beliefs,"actualDirectObservationsOutsideTheseExactSourceBytes":outside,"realWorldSourceIndependenceEstablished":false})}).collect::<Vec<_>>();
  findings.push(json!({"signature":{"predicate":a["predicate"],"arguments":a["arguments"]},"status":policy,"actualOpposingPolarityAcrossDirectAndDerivedEvidence":disputed,"opposedConditionalDerivations":proof_conflict,"exactObjectiveArgumentMentions":referenced_args,"objectiveBindingIndependentlyEstablished":false,"actualDirectStatements":cites,"actualConditionalProofs":traces,"actualConditionalAlternativeSourceContentCohorts":relation_cohorts,"actualLogicalOriginalContentDependencyByPolarity":logical_dependency,"allAdmittedOriginalWitnessesRetained":true,"totalDirectStatements":original.len(),"totalConditionalProofs":derivations.len(),"sharedOriginalsBetweenDirectAndDerived":premise_roots.intersection(&direct_origins).copied().collect::<Vec<_>>(),"sourceIndependenceEstablished":false,"sourceTruthEstablished":false,"sameRealWorldContextEstablished":false}));
 }
 findings.sort_by_key(|r|(std::cmp::Reverse(r["actualOpposingPolarityAcrossDirectAndDerivedEvidence"]==true),std::cmp::Reverse(r["exactObjectiveArgumentMentions"].as_array().map(Vec::len).unwrap_or(0)),r["signature"].to_string()));
 let disagreements=findings.iter().filter(|f|f["actualOpposingPolarityAcrossDirectAndDerivedEvidence"]==true||f["opposedConditionalDerivations"]==true).count();
 Ok(json!({"schema":"asterion.control.reconciled-original-source-evidence/1","originalObjective":objective,"comparedRelations":findings.len(),"opposedRelationCount":disagreements,"findings":findings,"interpretation":"These are agreements or oppositions between original source readings and independently replayed conditional derivations; they do not establish which account is true or independent.","objectiveComplete":false,"additionalFetchAuthorized":false,"externalEffectsAuthorized":false}))
}

/// Exact legacy completed receipts retained only a presentation prefix. Reopen
/// those receipts without silently rewriting them; newly computed comparisons
/// must match the complete evidence profile including source content cohorts.
pub(super) fn same_reopened_synthesis(retained:&Value,current:&Value)->bool{
 if retained==current{return true;}let mut previous=current.clone();if let Some(rows)=previous["findings"].as_array_mut(){for row in rows{if let Some(o)=row.as_object_mut(){o.remove("actualLogicalOriginalContentDependencyByPolarity");}}}if retained==&previous{return true;}let Some(rows)=retained["findings"].as_array()else{return false;};if rows.iter().any(|r|r.get("actualConditionalAlternativeSourceContentCohorts").is_some()||r.get("allAdmittedOriginalWitnessesRetained").is_some()){return false;}
 let mut legacy=current.clone();let Some(findings)=legacy["findings"].as_array_mut()else{return false;};for row in findings{if let Some(obj)=row.as_object_mut(){obj.remove("actualConditionalAlternativeSourceContentCohorts");obj.remove("actualLogicalOriginalContentDependencyByPolarity");obj.remove("allAdmittedOriginalWitnessesRetained");}if let Some(a)=row["actualConditionalProofs"].as_array_mut(){a.truncate(6);}if let Some(a)=row["actualDirectStatements"].as_array_mut(){a.truncate(12);}}retained==&legacy
}
