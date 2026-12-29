//! Shared answer-level proof aggregation. Separate original queries may
//! communicate the same witnessed proposition, but never share bindings
//! unless the original semantic scope established that join. A full query
//! answer is compressed only when every original binding and proof is
//! still represented, in the same time and language context.
use super::*;
#[derive(Clone)]
pub(super) struct Claim{pub atom:Atom,pub surface:Value,pub evidence:Value,pub rows:BTreeSet<usize>}
pub(super) struct Arm{pub ordinal:usize,pub language:String,pub claims:Vec<Claim>,pub receipt:Value}
pub(super) fn no_extra_scope(m:&Value,r:&Value)->bool{
 m["act"]=="query"&&!read_only_context(m)&&m["explain"]!=true&&m["conversationIntent"]["explanatoryPurpose"]!=true&&m["relativeConjunction"]!=true
 &&["openEventFrame","purposeExplanation","sourceTypedAnswerConstraint","sourceTypedAnswerConstraints","scenarioSource","excludedBinding","actualFactorizedJointDiscourse","sourceQuantifierScope","sourceComposedScope","actualOriginalContextOperation"].iter().all(|k|m[*k].is_null())
 &&r["status"]=="supported"&&r["closureComplete"]==true&&r["absenceIsFalse"]==false&&r["conflicts"].as_array().is_some_and(Vec::is_empty)
 &&["reviewedSourceQuery","conditionalSolutions","actualFactorizedJointAnswer","actualContextualProofQueryScopes"].iter().all(|k|r[*k].is_null())
}
struct ReceiptSurfaces<'a>{program:Option<&'a serde_json::Map<String,Value>>,meaning:BTreeMap<String,&'a Value>}
impl<'a> ReceiptSurfaces<'a>{
 fn new(r:&'a Value,lang:&str)->Self{
  let p=&r["actualResumableProofDiscourseProgram"];let program=if p["actualAllOriginalAnswerGroupsPreserved"]==true&&p["actualAllNativeSurfacesQualified"]==true&&p["program"]["explanation"]!=true&&p["program"]["language"]==lang{p["program"]["surfaces"].as_object()}else{None};
  let mut meaning=BTreeMap::new();let p=&r["actualMeaningCommunicativeProgram"];
  if p["allCurrentAnswerBindingsRealized"]==true&&p["allOriginalQueryRelationsRealized"]==true{
   if p["actualAnswerGroups"].as_array().is_some_and(|groups|groups.iter().all(|g|g["actualExplanation"].as_array().is_some_and(Vec::is_empty))){
    for g in p["actualAnswerGroups"].as_array().into_iter().flatten(){for row in g["actualClaimRealizations"].as_array().into_iter().flatten(){if row["outputLanguage"]!=lang{continue;}if let Ok(atom)=decode::<Atom>(&row["atom"],"actual retained claim surface"){meaning.entry(atom.key()).or_insert(&row["nativeRealization"]);}}}
   }
  }Self{program,meaning}
 }
 fn get(&self,key:&str)->Option<Value>{self.program.and_then(|m|m.get(key)).or_else(||self.meaning.get(key).copied()).filter(|v|v["text"].as_str().is_some_and(|t|!t.trim().is_empty())).cloned()}
}
pub(super) fn arm(s:&mut Interaction,row:&Value,ordinal:usize,grant:&Value,c:&AtomicBool,budget:&mut u64)->Result<Option<Arm>,String>{
 let m=&row["meaning"];let r=&row["answerReceipt"];if row["answered"]!=true||!no_extra_scope(m,r)||*budget==0{return Ok(None);}
 let language=row["answerLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).unwrap_or(&s.language).to_owned();
 let q=atoms(m)?;if q.is_empty()||q.iter().any(|a|a.predicate.starts_with("event_"))||!s.knowledge.query_complete(&q){return Ok(None);}
 let time:Option<i64>=if row.get("answerTime").is_some(){decode(&row["answerTime"],"source answer time")?}else{s.time};if time!=s.time{return Ok(None);}
 let same_revision=row["answerKnowledgeRevision"].as_str()==Some(s.knowledge.revision.as_str());
 if !same_revision&&q.iter().any(|a|a.arguments.iter().any(|v|!semantic::variables(v).is_empty())){return Ok(None);}
 let Some(solutions)=r["solutions"].as_array().filter(|v|!v.is_empty())else{return Ok(None);};// Do not flatten a relation of multiple solution tuples into a list of
 // independent facts: that would obscure the original joint binding.
 // Such answers retain their original grouped proof discourse.
 if q.len()>1&&solutions.len()>1{return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut extent=0u64;let mut claims=BTreeMap::<String,Claim>::new();let mut order=vec![];let mut groups=vec![];let surfaces=ReceiptSurfaces::new(r,&language);
 let old_lang=std::mem::replace(&mut s.language,language.clone());
 let result=(||->Result<Option<Arm>,String>{
  for solution in solutions{
   let bindings=decode::<Bindings>(&solution["bindings"],"original independently evaluated answer binding")?;let mut group=vec![];
   for clause in &q{
    if c.load(Ordering::Acquire)||*budget==0{return Ok(None);}*budget-=1;
    let a=semantic::substitute_atom(clause,&bindings)?;if a.validate(true).is_err(){return Ok(None);}let key=a.key();group.push(key.clone());
    if let Some(claim)=claims.get_mut(&key){claim.evidence["actualOriginalBindingOccurrences"].as_array_mut().unwrap().push(json!(bindings));continue;}
    let exact=solution["evidence"].as_array().into_iter().flatten().filter(|w|w["atom"]==json!(a)&&w["supportsRequestedPolarity"]==true).collect::<Vec<_>>();if exact.is_empty(){return Ok(None);}
    let current=s.knowledge.query(&a,time)?;if current["status"]!="supported"||current["closureComplete"]!=true{return Ok(None);}
    let retained=exact.iter().filter(|w|current["positive"].as_array().into_iter().flatten().any(|p|p["belief"]==w["belief"]&&p["sources"]==w["sources"]&&p["atom"]==w["atom"])).map(|w|(*w).clone()).collect::<Vec<_>>();if retained.is_empty(){return Ok(None);}
    let replay=if let Some(v)=surfaces.get(&key){Some(v)}else{
     // Reuse already generated exact native surfaces before spending an
     // additional physical work grant. No content/arity cutoff.
     if *budget<16{return Ok(None);}*budget-=16;
     let proposed=if language=="en"{surface_graph::realize_atom(s,&a,grant,c)}else{surface_graph::realize_multilingual(s,&a,grant,c)};
     match proposed{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}
    };let Some(surface)=replay else{return Ok(None);};if surface["text"].as_str().is_none_or(|v|v.trim().is_empty()){return Ok(None);}
    let proof=json!({"actualOriginalBindingOccurrences":[bindings],"exactNativeWitnesses":retained,"actualCurrentProofBeliefIds":current["positive"].as_array().into_iter().flatten().filter_map(|v|v["belief"].as_str()).collect::<Vec<_>>()});
    extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&proof)?.saturating_add(crate::cognition::workspace::serialized_extent(&surface)?).saturating_mul(8));if extent>memory/4{return Ok(None);}
    order.push(key.clone());claims.insert(key,Claim{atom:a,surface,evidence:proof,rows:BTreeSet::from([ordinal])});
   }
   groups.push(json!({"actualOriginalBinding":bindings,"actualGroundPropositionKeys":group}));
  }if claims.is_empty(){return Ok(None);}
  let receipt=json!({"actualOriginalClauseOrdinal":ordinal,"actualExactQuery":q,"actualAllOriginalBindingGroups":groups,"actualOriginalScopeSpan":row["sourceSpan"],"actualProofRevision":s.knowledge.revision,"actualOriginalProofRevision":row["answerKnowledgeRevision"],"actualOriginalOutcomeDigest":digest("control.turn.original-answer-outcome",&json!([r["status"],r["closureComplete"],r["solutions"],r["conflicts"]]))?,"actualOriginalAnswerTime":time,"actualCompleteSourceProofCoverage":true});
  Ok(Some(Arm{ordinal,language:language.clone(),claims:order.into_iter().filter_map(|k|claims.remove(&k)).collect(),receipt}))
 })();s.language=old_lang;result
}
/// Reflect independently admitted owner assertions in natural language.
/// Each surface must realize the exact current proposition and trace the
/// original owner source. This is acknowledgment, not a new observation.
pub(super) fn assertion_arm(s:&mut Interaction,row:&Value,ordinal:usize,grant:&Value,c:&AtomicBool,budget:&mut u64)->Result<Option<Arm>,String>{
 let m=&row["meaning"];let receipt=&row["answerReceipt"];let lang=row["answerLanguage"].as_str().filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).unwrap_or(&s.language).to_owned();
 let time:Option<i64>=if row.get("answerTime").is_some(){decode(&row["answerTime"],"source assertion time")?}else{s.time};if time!=s.time||*budget==0{return Ok(None);}
 let atoms=atoms(m)?;if atoms.is_empty()||atoms.iter().any(|a|a.validate(true).is_err())||!s.knowledge.query_complete(&atoms){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if crate::cognition::workspace::serialized_extent(receipt)?.saturating_mul(8)>memory{return Ok(None);}
 let surfaces=ReceiptSurfaces::new(receipt,&lang);let old=std::mem::replace(&mut s.language,lang.clone());let result=(||->Result<Option<Arm>,String>{
  let mut claims=vec![];let mut extent=0u64;for atom in atoms{if c.load(Ordering::Acquire)||*budget==0{return Ok(None);}*budget-=1;
   let current=s.knowledge.query(&atom,time)?;if current["status"]!="supported"||current["closureComplete"]!=true{return Ok(None);}
   let exact=receipt["solutions"].as_array().into_iter().flatten().flat_map(|r|r["evidence"].as_array().into_iter().flatten()).filter(|w|w["atom"]==json!(atom)&&w["sources"].as_array().is_some_and(|sources|sources.iter().any(|source|source.as_str()==Some(s.source.as_str())))&&current["positive"].as_array().into_iter().flatten().any(|p|p["belief"]==w["belief"]&&p["sources"]==w["sources"]&&p["atom"]==w["atom"])).cloned().collect::<Vec<_>>();if exact.is_empty(){return Ok(None);}
   let surface=if let Some(v)=surfaces.get(&atom.key()){Some(v)}else{if *budget<16{return Ok(None);}*budget-=16;let result=if lang=="en"{surface_graph::realize_atom(s,&atom,grant,c)}else{surface_graph::realize_multilingual(s,&atom,grant,c)};match result{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>None,Err(e)=>return Err(e)}};let Some(surface)=surface else{return Ok(None);};if surface["text"].as_str().is_none_or(|v|v.trim().is_empty()){return Ok(None);}
   let evidence=json!({"exactNativeOwnerAssertionWitnesses":exact,"actualOriginalOwnerSource":s.source,"actualOriginalSourceSpan":row["sourceSpan"],"actualCurrentProofBeliefIds":current["positive"].as_array().into_iter().flatten().filter_map(|v|v["belief"].as_str()).collect::<Vec<_>>(),"actualOwnerAttributedNotIndependentObservation":true});extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&evidence)?.saturating_add(crate::cognition::workspace::serialized_extent(&surface)?).saturating_mul(8));if extent>memory/4{return Ok(None);}
   claims.push(Claim{atom,surface,evidence,rows:BTreeSet::from([ordinal])});
  }
  Ok(Some(Arm{ordinal,language:lang.clone(),claims,receipt:json!({"actualOriginalOwnerStatementOrdinal":ordinal,"actualOriginalSource":s.source,"actualOriginalSourceSpan":row["sourceSpan"],"actualOriginalSourceTextSha256":asterion_store::persistence::hash(row["originalText"].as_str().unwrap_or("").as_bytes()),"actualOriginalAdmittedPropositions":m["atoms"],"actualExactCurrentProofRevision":s.knowledge.revision,"actualOwnerAttributedNotIndependentObservation":true})}))
 })();s.language=old;result
}
fn punctuation(text:&str,lang:&str)->String{let t=text.trim();if t.ends_with(['.','!','?','。','！','？']){t.into()}else{format!("{t}{}",if lang=="ja"{"。"}else{"."})}}
/// Compress a contiguous set of independent answer arms. All binding
/// groups remain in the receipt. Shared assertions are uttered once;
/// related surface clauses may coordinate only after native grammar
/// replay, and never imply a new semantic relation.
pub(super) fn combine(s:&mut Interaction,arms:Vec<Arm>,grant:&Value,c:&AtomicBool,budget:&mut u64)->Result<(String,Value),String>{
 let lang=arms.first().map(|a|a.language.clone()).unwrap_or_else(||s.language.clone());
 let mut claims=Vec::<Claim>::new();let mut index=BTreeMap::<String,usize>::new();let mut evidence=vec![];
 for arm in arms{evidence.push(arm.receipt);for claim in arm.claims{let key=claim.atom.key();if let Some(&i)=index.get(&key){claims[i].rows.insert(arm.ordinal);let old=claims[i].evidence["actualSharedOriginalArmWitnesses"].as_array_mut();if let Some(old)=old{old.push(claim.evidence);}else{claims[i].evidence["actualSharedOriginalArmWitnesses"]=json!([claim.evidence]);}}else{index.insert(key,claims.len());claims.push(claim);}}}
 let old_lang=std::mem::replace(&mut s.language,lang.clone());let result=(||->Result<(String,Value),String>{
  let mut parts=vec![];let mut units=vec![];let mut i=0;let mut failed_group_until=0usize;
  while i<claims.len(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: native turn proof synthesis".into());}let l=&claims[i];let mut actual=None;
   // Coordinate a whole contiguous semantic component, rather than a
   // chain of isolated pairs. Reuse complete original source-replayed
   // clause surfaces; only presentation is composed, never answer joins.
   if i>=failed_group_until&&*budget>=1152&&l.atom.arguments.first().is_some_and(Value::is_string){
    let mut width=1usize;let maximum_width=usize::try_from(*budget/384).unwrap_or(usize::MAX);
    for claim in claims.iter().skip(i+1){if width>=maximum_width||claim.atom.arguments.first()!=l.atom.arguments.first()||claims[i..i+width].iter().any(|a|a.atom.opposite()==claim.atom)||claim.surface["actualSourceAttributedSurfaceNotGeneratedGrammar"]==true{break;}width+=1;}
    if width>=3&&l.surface["actualSourceAttributedSurfaceNotGeneratedGrammar"]!=true{
     let group=&claims[i..i+width];let surfaces=group.iter().map(|r|&r.surface).collect::<Vec<_>>();let witness=json!({"actualIndependentOriginalClauses":group.iter().map(|c|&c.rows).collect::<Vec<_>>(),"actualOrderedExactSourceClaims":group.iter().map(|c|&c.atom).collect::<Vec<_>>(),"actualAllIndependentOriginalProofs":group.iter().map(|c|&c.evidence).collect::<Vec<_>>(),"actualSharedCanonicalSubject":l.atom.arguments.first(),"actualSameLanguageSourceSurfaces":lang,"semanticJoining":false,"actualNoCrossClauseBindingJoin":true});
     let mut local=grant.clone();local["work"]=json!(*budget);
     let result=super::super::multilingual_discourse::compose_group(s,&surfaces,super::super::multilingual_discourse::Relation::All,&witness,&local,c)?;
     *budget=budget.saturating_sub(result.work);
     if let Some(surface)=result.surface.filter(|r|r["allOriginalSemanticClausesPreserved"]==true&&r["actualNoContraryCompleteRetainedReading"]==true&&r["actualOriginalCanonicalClaims"]==json!(group.iter().map(|c|&c.atom).collect::<Vec<_>>())){
      let text=punctuation(surface["text"].as_str().unwrap_or(""),&lang);parts.push(text.clone());units.push(json!({"actualText":text,"actualGroundClaims":group.iter().map(|c|&c.atom).collect::<Vec<_>>(),"actualOriginalSourceClauseOrdinals":group.iter().map(|c|&c.rows).collect::<Vec<_>>(),"actualNativeWholeGroupComposition":surface,"actualIndependentAnswerScopeNotJoined":true}));i+=width;continue;
     }else{failed_group_until=i+width;}
    }
   }
   if let Some(r)=claims.get(i+1).filter(|r|l.atom.arguments.first().is_some_and(|v|r.atom.arguments.first()==Some(v))&&l.atom.opposite()!=r.atom){
    if i>=failed_group_until&&*budget>=128{let pair_grant=(*budget).min(512);*budget-=pair_grant;let mut local=grant.clone();local["work"]=json!(pair_grant);let witness=json!({"actualIndependentOriginalClauses":[l.rows,r.rows],"exactSourceClaims":[l.atom,r.atom],"actualIndependentProofs":[l.evidence,r.evidence],"semanticJoining":false});
     let composed=if lang=="en"{surface_graph::compose_proof_pair(s,&l.surface,&r.surface,false,&witness,&local,c)}else if matches!(lang.as_str(),"fr"|"de"){multilingual_discourse::compose(s,&l.surface,&r.surface,multilingual_discourse::Relation::All,&witness,&local,c)}else{Ok(None)};
     match composed{Ok(Some(v))if v["text"].is_string()=>actual=Some(v),Ok(_)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{},Err(e)=>return Err(e)}
    }
   }
   if let Some(v)=actual{let text=punctuation(v["text"].as_str().unwrap_or(""),&lang);parts.push(text.clone());units.push(json!({"actualText":text,"actualGroundClaims":[l.atom,claims[i+1].atom],"actualOriginalSourceClauseOrdinals":[l.rows,claims[i+1].rows],"actualNativeSurfaceComposition":v}));i+=2;}
   else{let text=punctuation(l.surface["text"].as_str().unwrap_or(""),&lang);parts.push(text.clone());units.push(json!({"actualText":text,"actualGroundClaims":[l.atom],"actualOriginalSourceClauseOrdinals":l.rows,"actualNativeSurface":l.surface}));i+=1;}
  }
  let text=parts.join(if lang=="ja"{""}else{" "});let proof=claims.iter().map(|v|json!({"atom":v.atom,"actualOriginalSourceClauseOrdinals":v.rows,"actualCurrentSourceProof":v.evidence})).collect::<Vec<_>>();
  Ok((text,json!({"actualAllOriginalIndependentAnswerScopes":evidence,"actualSharedGroundPropositions":proof,"actualNativeSurfaceUnits":units,"allOriginalAnswerBindingsPreserved":true,"actualNoCrossClauseBindingJoin":true,"newWorldFactsAsserted":false,"actualLanguage":lang})))
 })();s.language=old_lang;result
}
