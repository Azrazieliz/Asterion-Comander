//! Ordinary open and compound questions can reuse independently acquired
//! class definitions as conditional relations. The learned relation never
//! enters the persistent knowledge closure. Join against original direct
//! evidence with the exact native unifier and preserve direct answers.
use super::*;

struct Budget{work:u64,maximum:u64,extent:u64,memory:u64}
impl Budget{
 fn take(&mut self,n:u64)->Result<(),String>{self.work=self.work.saturating_add(n);if self.work>self.maximum{return Err("E_RESOURCE: acquired concept open binding work".into());}Ok(())}
 fn retain(&mut self,v:&Value)->Result<(),String>{self.extent=self.extent.saturating_add(crate::cognition::workspace::serialized_extent(v)?.saturating_mul(4));if self.extent>self.memory{return Err("E_RESOURCE: acquired concept open binding evidence extent".into());}Ok(())}
}
#[derive(Clone)]
struct Candidate{atom:Atom,evidence:Value,learned:bool}
#[derive(Clone)]
struct Joined{bindings:Bindings,evidence:Vec<Value>,learned:bool}
fn query(s:&Interaction,a:&Atom,b:&mut Budget)->Result<Value,String>{
 b.take(1)?;let result=s.knowledge.query(a,s.time)?;
 let extent=crate::cognition::workspace::serialized_extent(&result)?;
 b.take(extent.div_ceil(64))?;if extent.saturating_mul(4)>b.memory{return Err("E_RESOURCE: original learned binding query evidence extent".into());}Ok(result)
}
pub(super) fn original_roots(h:&Value)->BTreeSet<&str>{h["fitSourceRoots"].as_array().into_iter().flatten().chain(h["heldoutSourceRoots"].as_array().into_iter().flatten()).filter_map(Value::as_str).collect()}
pub(super) fn independent_proofs(proof:&Value,prior:&BTreeSet<&str>)->Vec<Value>{
 proof["positive"].as_array().into_iter().flatten().filter(|row|row["sources"].as_array().is_some_and(|roots|!roots.is_empty()&&roots.iter().all(|v|v.as_str().is_some_and(|root|!prior.contains(root))))).cloned().collect()
}
fn hypothesis_bindings(s:&Interaction,r:&Value,h:&Value,class_identity:&Value,original:&Atom,b:&mut Budget,c:&AtomicBool)->Result<Vec<Candidate>,String>{
 let formula=alternative_definition::clauses(h)?;let features=&formula[0];
 let mut possible:Option<BTreeSet<String>>=None;
 let original_entity=&original.arguments[0];if let Some(name)=original_entity.as_str(){possible=Some(BTreeSet::from([name.to_owned()]));}
 // Each frozen definition contains a reusable entity role. Discover
 // actual grounded candidates through its existing predicate index, not
 // a pre-enumerated entity dictionary or a product-specific inventory.
 if possible.is_none(){let mut union=BTreeSet::new();for clause in &formula{let mut clause_candidates:Option<BTreeSet<String>>=None;for feature in clause{if c.load(Ordering::Acquire){return Err("E_CANCELLED: acquired concept binding search".into());}
   if !feature.arguments.iter().any(|term|semantic::variables(term).contains("entity")){continue;}
   let observed=query(s,feature,b)?;if observed["closureComplete"]!=true{return Ok(vec![]);}
   let names=observed["positive"].as_array().into_iter().flatten().filter_map(|row|row["bindings"]["entity"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
   if let Some(old)=clause_candidates.as_mut(){old.retain(|name|names.contains(name));}else{clause_candidates=Some(names);}
   if clause_candidates.as_ref().is_some_and(BTreeSet::is_empty){break;}
 }if let Some(clause_candidates)=clause_candidates{union.extend(clause_candidates);}}possible=Some(union);}
 let Some(possible)=possible else{return Ok(vec![]);};let prior_sources=original_roots(h);let mut out=vec![];
 for name in possible{if c.load(Ordering::Acquire){return Err("E_CANCELLED: acquired concept binding search".into());}
  let class_atom=Atom{predicate:original.predicate.clone(),arguments:vec![json!(name),original.arguments[1].clone()],negative:false};
  let direct=query(s,&class_atom,b)?;if direct["status"]!="unknown"||direct["closureComplete"]!=true{continue;}
  let bindings=Bindings::from([("entity".into(),json!(name))]);
  let mut witnessed=vec![];let mut all=true;let mut independent=true;
  if alternative_definition::disjunctive(h){let Some(result)=formula_current(s,&formula,&name,&prior_sources,false,b.maximum.saturating_sub(b.work),b.memory.saturating_sub(b.extent),c)?else{return Err("E_RESOURCE: heterogeneous acquired concept binding proof".into());};b.take(result.work)?;all=result.matched;independent=result.fresh;witnessed=result.proofs;}else if relational_features::generalized(features){
   let (bound,used)=relational_features::current_positive(s,features,&name,&prior_sources,false,b.maximum.saturating_sub(b.work),b.memory.saturating_sub(b.extent),c)?;
   b.take(used)?;all=bound.is_some();
   if let Some(rows)=bound{independent=rows.iter().all(|v|v["actualIndependentCurrentFeatureWitnesses"].as_array().is_some_and(|p|!p.is_empty()));witnessed=rows;}
  }else{for feature in features{let atom=semantic::substitute_atom(feature,&bindings)?;if atom.validate(true).is_err(){all=false;break;}
   let proof=query(s,&atom,b)?;if proof["status"]!="supported"||proof["closureComplete"]!=true{all=false;break;}
   let fresh=independent_proofs(&proof,&prior_sources);independent&=!fresh.is_empty();
   witnessed.push(json!({"actualGroundFeature":atom,"actualCurrentProof":proof,"actualIndependentCurrentFeatureWitnesses":fresh}));
  }}
  if !all||(!alternative_definition::disjunctive(h)&&witnessed.len()!=features.len())||features.is_empty(){continue;}
  let prior_entity=r["actualSourceConnectedPartition"].as_array().into_iter().flatten().flat_map(|group|group["actualOriginalEntityLabels"].as_array().into_iter().flatten()).any(|entity|entity.as_str()==Some(name.as_str()));
  let row=json!({"actualGroundConditionalClass":class_atom,"actualOriginalQueryClass":original,"actualSourceConceptRecord":r["conceptSource"],"actualFrozenFitOnlyDefinitionDigest":h["actualFrozenFitOnlyDefinitionDigest"],"actualExactCurrentCrossLanguageClassIdentity":class_identity,"actualOriginalDefinitionDependencies":[h["fitSourceRoots"],h["heldoutSourceRoots"]],"actualCurrentGroundFeatureProofs":witnessed,"actualAlternativeDefinitionOperator":h["hypothesizedDefinition"]["operator"],"actualCurrentConditionalMembershipPredicted":true,"actualCurrentFeatureEvidenceDisjointFromFrozenFitAndHeldout":independent,"actualEntityAbsentFromFrozenFitAndHeldout":!prior_entity,"actualFreshSourceQualifiedMechanismApplication":independent&&!prior_entity,"actualIndependentCurrentMembershipOutcomeObserved":false,"actualDirectCurrentClassProof":direct,"membershipFactEstablished":false,"transferSuccessIndependentlyEstablished":false});
  b.retain(&row)?;out.push(Candidate{atom:class_atom,evidence:row,learned:true});
 }Ok(out)
}
fn candidates(s:&Interaction,original:&Atom,grant:&Value,b:&mut Budget,c:&AtomicBool,live:&BTreeMap<&str,&Fact>)->Result<Vec<Candidate>,String>{
 let observed=query(s,original,b)?;if observed["closureComplete"]!=true{return Ok(vec![]);}
 let mut direct=BTreeMap::<String,Candidate>::new();
 for row in observed["positive"].as_array().into_iter().flatten(){let atom=decode::<Atom>(&row["atom"],"direct original relation binding")?;if atom.validate(true).is_err(){continue;}let key=atom.key();if direct.contains_key(&key){continue;}let proof=query(s,&atom,b)?;if proof["status"]!="supported"||proof["closureComplete"]!=true{continue;}b.retain(&proof)?;direct.insert(key,Candidate{atom,evidence:proof,learned:false});}
 if original.predicate!="be"||original.negative||original.arguments.len()!=2||original.arguments[1].as_str().is_none(){return Ok(direct.into_values().collect());}
 let class=original.arguments[1].as_str().unwrap_or("");
 let mut records=current_records(s,class).into_iter().map(|r|(r,Value::Null)).collect::<Vec<_>>();
 if records.is_empty(){for candidate in available_classes(s){if candidate==class{continue;}let matching=current_records(s,&candidate);if matching.is_empty(){continue;}b.take(1)?;
  let other=Atom{predicate:"be".into(),arguments:vec![original.arguments[0].clone(),json!(candidate)],negative:true};
  if let Some(proof)=cross_context_correction::class_concept_mapping(original,&other,grant,c)?.filter(|v|v["actualCompleteExactSourceConceptIdentity"]==true){for r in matching{records.push((r,proof.clone()));}}
 }}
 let mut learned=BTreeMap::<String,Candidate>::new();let mut frozen=BTreeSet::new();
 for(r,identity)in records{for h in r["hypotheses"].as_array().into_iter().flatten().filter(|h|qualified(h)){if c.load(Ordering::Acquire){return Err("E_CANCELLED: acquired concept definition search".into());}
  b.take(h["actualOriginalSourceWitnessPins"].as_object().map_or(1,|v|v.len()as u64).max(1))?;
  if !source_digest_valid(s,h,r,live)?||!frozen.insert(h["actualFrozenFitOnlyDefinitionDigest"].to_string()){continue;}
  for candidate in hypothesis_bindings(s,r,h,&identity,original,b,c)?{let key=candidate.atom.key();if direct.contains_key(&key){continue;}
   if let Some(old)=learned.get_mut(&key){old.evidence["actualAlternativeQualifiedConceptHypotheses"].as_array_mut().ok_or("E_INTEGRITY: open concept alternatives")?.push(candidate.evidence);}else{let mut wrapped=candidate;wrapped.evidence=json!({"actualAlternativeQualifiedConceptHypotheses":[wrapped.evidence],"actualConditionalMembershipPredicted":true,"membershipFactEstablished":false});learned.insert(key,wrapped);}
  }
 }}
 let mut rows=direct.into_values().collect::<Vec<_>>();rows.extend(learned.into_values());Ok(rows)
}
fn display(bindings:&Value)->String{let Some(values)=bindings.as_object()else{return String::new();};values.iter().map(|(role,value)|{let text=value.as_str().map(str::to_owned).unwrap_or_else(||value.to_string());if values.len()==1{text}else{format!("{role}: {text}")}}).collect::<Vec<_>>().join(", ")}
fn introduction(language:&str,verified:bool)->&'static str{match(language,verified){("fr",true)=>"Correspondances vérifiées :",("de",true)=>"Verifizierte Übereinstimmungen:",("ja",true)=>"確認済みの該当項目：",(_,true)=>"Verified matches:",("fr",false)=>"Correspondances supplémentaires possibles, prévues par les concepts appris mais non établies comme faits :",("de",false)=>"Weitere mögliche Übereinstimmungen, durch gelernte Begriffe vorhergesagt, aber nicht als Tatsachen belegt:",("ja",false)=>"学習した概念から予測される追加候補（事実として未確認）：",(_,false)=>"Additional possible matches predicted by learned concepts, not established as facts:"}}
pub(super) fn predict(s:&mut Interaction,queries:&[Atom],grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !matches!(s.answers["status"].as_str(),Some("unknown"|"supported"))||queries.iter().any(|a|a.validate(false).is_err())||!queries.iter().any(|a|a.predicate=="be"&&!a.negative&&a.arguments.len()==2&&a.arguments[1].is_string()){return Ok(false);}
 let wanted=queries.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
 if wanted.is_empty(){return Ok(false);}
 let mut b=Budget{work:0,maximum:grant["work"].as_u64().unwrap_or(0),extent:0,memory:grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4};
 let run=(||->Result<Option<(Vec<Value>,Vec<String>)>,String>{
  let live=s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)).map(|f|(f.id.as_str(),f)).collect::<BTreeMap<_,_>>();
  let mut relations=vec![];for (ordinal,q) in queries.iter().enumerate(){let rows=candidates(s,q,grant,&mut b,c,&live)?;if rows.is_empty(){return Ok(None);}relations.push((ordinal,q,rows));}
  if !relations.iter().any(|(_,_,rows)|rows.iter().any(|r|r.learned)){return Ok(None);}
  relations.sort_by_key(|(_,_,rows)|rows.len());let mut joined=vec![Joined{bindings:Bindings::new(),evidence:vec![],learned:false}];
  for (ordinal,q,rows) in &relations{let mut next=Vec::new();for prefix in joined{for row in rows{if c.load(Ordering::Acquire){return Err("E_CANCELLED: acquired concept conjunctive join".into());}b.take(1)?;
    let mut bindings=prefix.bindings.clone();if !semantic::unify_atom(q,&row.atom,&mut bindings)?{continue;}let mut evidence=prefix.evidence.clone();evidence.push(json!({"actualOriginalQueryAtomOrdinal":ordinal,"actualExactGroundConjunct":row.atom,"actualReadOnlyConditionalConceptUsed":row.learned,"actualConjunctEvidence":row.evidence}));
    let joined_wire=json!([bindings,evidence]);b.retain(&joined_wire)?;next.push(Joined{bindings,evidence,learned:prefix.learned||row.learned});
  }}if next.is_empty(){return Ok(None);}joined=next;}
  let direct=s.answers["solutions"].as_array().into_iter().flatten().map(|r|r["bindings"].to_string()).collect::<BTreeSet<_>>();
  let mut solutions=BTreeMap::<String,Value>::new();for row in joined{if !row.learned||row.bindings.len()!=wanted.len()||!wanted.iter().all(|name|row.bindings.get(name).is_some_and(|v|semantic::variables(v).is_empty())){continue;}
   let key=serde_json::to_string(&row.bindings).map_err(|e|e.to_string())?;if direct.contains(&key){continue;}
   let proof=json!({"bindings":row.bindings,"actualConjunctiveEvidence":row.evidence,"actualAllOriginalConjunctsAccountedFor":true,"actualSharedBindingsGrounded":true,"actualConditionalMechanismUsed":true,"sourceTruthIndependentlyEstablished":false});
   if let Some(existing)=solutions.get_mut(&key){existing["actualAlternativeConditionalBindingProofs"].as_array_mut().ok_or("E_INTEGRITY: concept conjunctive alternatives")?.push(proof);}else{solutions.insert(key,json!({"bindings":proof["bindings"],"actualAlternativeConditionalBindingProofs":[proof]}));}
  }
  if solutions.is_empty(){return Ok(None);}let rows=solutions.into_values().collect::<Vec<_>>();let mut lines=vec![];
  if !direct.is_empty(){lines.push(introduction(&s.language,true).to_owned());for row in s.answers["solutions"].as_array().into_iter().flatten(){let text=display(&row["bindings"]);if !text.is_empty(){lines.push(text);}}}
  lines.push(introduction(&s.language,false).to_owned());for row in &rows{lines.push(display(&row["bindings"]));}
  Ok(Some((rows,lines)))
 })();s.total_work=s.total_work.saturating_add(b.work.min(b.maximum));
 match run{Ok(Some((rows,lines)))=>{s.answers["actualConditionalNativeConceptInference"]=json!({"actualOriginalNativeQueryAtoms":queries,"actualConditionalSharedBindingSolutions":rows,"actualOriginalKnowledgeRevision":s.knowledge.revision,"actualOriginalVerifiedAnswersPreserved":true,"actualOriginalQueryEvidenceStatusPreserved":true,"actualOriginalObjectiveNotIndependentlyEstablishedByConditionalBinding":true,"actualDirectSourceConjunctsJoinedWithAcquiredConcepts":true,"worldFactsChanged":false,"externalEffectsAuthorized":false});s.responses.push(json!({"text":lines.join("\n"),"basis":"source-qualified-conditional-concept-binding"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)},Ok(None)=>Ok(false),Err(e)if e.starts_with("E_RESOURCE")=>Ok(false),Err(e)=>Err(e)}
}
