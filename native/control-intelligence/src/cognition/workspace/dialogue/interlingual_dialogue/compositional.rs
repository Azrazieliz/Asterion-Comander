//! Apply actual independently acquired multilingual role programs to a
//! complete ordinary event question. The projected query is explicitly
//! conditional on lexical meaning; direct target source proof remains
//! separate and no facts or universal relation identity are installed.
use super::*;
fn source_role(row:&Value)->Option<String>{
 let relation=row["grammaticalRelation"].as_str()?;let case=row["actualLexicalRoleOperator"]["actualOriginalCaseMarker"]["surface"].as_str().map(|s|s.to_lowercase());
 Some(if let Some(case)=case{format!("{relation}[{case}]")}else{relation.to_owned()})
}
fn native_target_role(role:&str,language:&str)->Option<String>{
 match role{
  "nsubj"=>Some("subject".into()),"obj"=>Some("object".into()),"iobj"=>Some("indirect-object".into()),"obl:tmod"=>Some("temporal".into()),"obl:loc"=>Some("location".into()),
  _=>{let(base,case)=role.split_once('[')?;let case=case.strip_suffix(']')?;if case.is_empty()||case.contains('+'){return None;}if base=="obl:tmod"{Some("temporal".into())}else if base=="obl:loc"{Some("location".into())}else if matches!(base,"obl"|"obl:arg"){Some(format!("oblique:{language}:{case}"))}else{None}}
 }
}
pub(super) fn program_roots(program:&Value)->BTreeSet<String>{
 program["actualOriginalReviewedWorkSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str)
  .chain(program["actualOriginalReviewedWorkSourceRoot"].as_str()).map(str::to_owned).collect()
}
fn atom(predicate:&str,arguments:Vec<Value>,negative:bool)->Atom{Atom{predicate:predicate.into(),arguments,negative}}
struct Grant{work:u64,cap:u64,memory:u64,retained:u64}
impl Grant{fn take(&mut self,n:u64)->Result<(),String>{let required=self.work.saturating_add(n);if required>self.cap{self.work=self.cap;return Err("E_RESOURCE: original learned event query grant".into());}self.work=required;Ok(())}fn keep(&mut self,v:&Value)->Result<(),String>{let required=self.retained.saturating_add(crate::cognition::workspace::serialized_extent(v)?.saturating_mul(4));if required>self.memory{return Err("E_RESOURCE: original learned event query receipt extent".into());}self.retained=required;Ok(())}}
fn lexical_candidates(s:&Interaction,frame:&Value,language:&str,lemma:&str,grant:&Value,c:&AtomicBool)->Result<BTreeMap<String,Vec<Value>>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut out=BTreeMap::<String,Vec<Value>>::new();
 let mut dictionary=control_language_structure::interlingual_bank::Bank::new(memory/3);
 for sense in match dictionary.english_senses(language,lemma,Some("VERB"),c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>vec![],Err(e)=>return Err(e)}{
  for member in sense["englishOriginalConcept"]["originalSynset"]["members"].as_array().into_iter().flatten().filter_map(Value::as_str){let p=member.to_lowercase();out.entry(p).or_default().push(json!({"actualOriginalInterlingualSense":sense,"currentPredicateIdentityNotEstablished":true}));}
 }
 let context=&s.meaning["foreignRoleShape"]["actualOriginalPredicateDependencyContext"];
 if context["actualNativePredicateByteSpan"]==frame["actualOriginalPredicateSpan"]&&context["worldFactsAsserted"]==false{
  let reports=s.evidence.reviewed_contextual_parallel_lexicons()?;
  for row in control_language_structure::parallel_lexical_bank::contextual_lookup(&reports,language,"en",lemma,"VERB",context)?{if let Some(p)=row["targetLemma"].as_str(){out.entry(p.into()).or_default().push(row);}}
 }Ok(out)
}
pub(super) fn open_event_query(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let frame=s.meaning["openEventFrame"].clone();if s.meaning["act"]!="query"||!frame.is_object()||s.meaning["actualEventRoleEquivalence"].is_object()||!s.knowledge.complete()||frame["grammaticalForm"]["kind"]!="simple-finite-indicative"{return Ok(false);}
 let Some(original_predicate)=frame["predicate"].as_str()else{return Ok(false);};let Some((language,lemma))=original_predicate.split_once(':').filter(|(l,w)|matches!(*l,"fr"|"de"|"ja")&&!w.contains(':'))else{return Ok(false);};
 let Some(roles)=frame["roles"].as_array()else{return Ok(false);};if roles.is_empty(){return Ok(false);}let Some(tense)=frame["grammaticalTense"].as_str()else{return Ok(false);};
 let mut values=BTreeMap::<String,Value>::new();for role in roles{let Some(label)=source_role(role)else{return Ok(false);};if values.insert(label,role["value"].clone()).is_some(){return Ok(false);}}
 let source_roles=values.keys().cloned().collect::<Vec<_>>();let wanted=roles.iter().flat_map(|r|semantic::variables(&r["value"])).collect::<BTreeSet<_>>();
 let original_atoms=atoms(&s.meaning)?;if original_atoms.iter().any(|a|!matches!(a.predicate.as_str(),"event_relation"|"event_argument"|"event_grammatical_tense"|"event_grammatical_form")){return Ok(false);}
 // Direct source predicate evidence is authoritative; never replace it
 // with a learned projection just because the other language answers.
 if s.knowledge.live_relation_beliefs("event_relation",2,s.time).any(|b|b.atom.arguments.get(1).and_then(Value::as_str)==Some(original_predicate)){return Ok(false);}
 let reports=s.evidence.reviewed_compositional_role_programs()?;if reports.is_empty(){return Ok(false);}
 let source_grant=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let transported=control_language_structure::parallel_argument_runtime::contextual_role_transport(&reports,language,"en",&source_roles,None,source_grant/3,memory/8,c)?;
 s.total_work=s.total_work.saturating_add(transported.work);let role_deferred=transported.deferred;let programs=transported.programs;if programs.is_empty(){return Ok(false);}
 let lexical=lexical_candidates(s,&frame,language,lemma,grant,c)?;if lexical.is_empty(){return Ok(false);}
 let mut g=Grant{work:0,cap:source_grant.saturating_sub(transported.work),memory:memory/4,retained:0};
 let mut readings=Vec::new();let mut unresolved=Vec::new();let mut learned=Vec::new();let mut joined_proofs=Vec::new();let mut learned_deferred=false;let mut target_proof_deferred=false;let mut seen=BTreeSet::new();let program_count=programs.len();
 let run=(||->Result<(),String>{
  for(program_index,program) in programs.into_iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original learned event interpretation".into());}
   let mut mapped=BTreeMap::<String,Value>::new();let mut native_targets=BTreeMap::<String,Value>::new();let mut valid=true;
   for edge in program["actualMappedRoleInventory"].as_array().into_iter().flatten(){let source=edge["sourceRole"].as_str().unwrap_or("");let target=edge["targetRole"].as_str().unwrap_or("");
    let Some(native)=native_target_role(target,"en")else{valid=false;break;};let Some(value)=values.get(source)else{valid=false;break;};if mapped.insert(native.clone(),value.clone()).is_some()||native_targets.insert(target.to_owned(),json!(native)).is_some(){valid=false;break;}
   }
   if !valid||mapped.len()!=values.len(){let gap=json!({"actualOriginalCompositionalRoleProgram":program,"actualOriginalRoleTargetRepresentationUnresolved":true,"actualOriginalWorkSourcesRequiredForThisInterpretation":program_roots(&program)});g.keep(&gap)?;unresolved.push(gap);continue;}
   for(predicate_index,(predicate,lexical_witnesses))in lexical.iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original learned event interpretation".into());}g.take(1)?;
    // The acquired semantic graph and existing native event observation
    // are alternative, complementary proofs over the same original role
    // inventory. Do not silently flatten the event into a binary atom.
    if s.learning.source_semantic.active_independent_bank(&s.model["revision"]){
     let pending=(program_count.saturating_sub(program_index+1)).saturating_mul(lexical.len()).saturating_add(lexical.len()-predicate_index).max(1);
     let allowance=g.cap.saturating_sub(g.work)/(pending as u64)/2;
     let mut available=allowance;let count=lexical_witnesses.len();for(i,lexical_witness)in lexical_witnesses.iter().enumerate(){if available==0{learned_deferred=true;break;}
      let share=(available/(count-i)as u64).max(1);let mut local=grant.clone();local["work"]=json!(share);local["memoryBytes"]=json!(memory.saturating_sub(g.retained));
      let (records,used,deferred)=acquired_frame::evaluate_event(s,&frame,&values,&program,&native_targets,predicate,lexical_witness,&local,c)?;
      g.take(used)?;available=available.saturating_sub(used);learned_deferred|=deferred;
      for record in records{if g.keep(&record).is_err(){learned_deferred=true;break;}learned.push(record);}
     }
    }
    // The existing native conjunctive engine indexes candidates and joins
    // all actual roles once, rather than repeatedly querying each event
    // and every factor for every tentative binding. Keep its exact full
    // proof, including conflicts and original renewable cursor.
    let mut internal="actual_transferred_event".to_owned();while wanted.contains(&internal){internal.push('_');}let ev=json!({"var":internal});
    let mut query_atoms=vec![atom("event_relation",vec![ev.clone(),json!(predicate)],frame["negative"]==true),atom("event_grammatical_tense",vec![ev.clone(),json!(tense)],false)];
    for(role,value)in &mapped{query_atoms.push(atom("event_argument",vec![ev.clone(),json!(role),value.clone()],false));}
    let pending=(program_count.saturating_sub(program_index+1)).saturating_mul(lexical.len()).saturating_add(lexical.len()-predicate_index).max(1);let remaining=g.cap.saturating_sub(g.work);if remaining==0{return Err("E_RESOURCE: native original event proof grant exhausted".into());}let mut local=grant.clone();local["work"]=json!((remaining/(pending as u64)).max(1));local["memoryBytes"]=json!(memory.saturating_sub(g.retained));
    let native=crate::cognition::workspace::query::execute(&s.knowledge,&query_atoms,s.time,None,&local,crate::cognition::workspace::query::Projection::Bindings,None,c)?;
    g.take(native["progress"]["workThisGrant"].as_u64().unwrap_or(0))?;let answer=&native["answer"];let complete=native["complete"]==true&&answer["closureComplete"]==true;
    let proof_digest=digest("control.exact-transferred-event-joined-proof",&json!([s.source,s.knowledge.revision,program["actualRoleProgramIdentity"],query_atoms,answer]))?;
    let receipt=json!({"actualJoinedEventProofIdentity":proof_digest,"actualExactNativeTargetQueryAtoms":query_atoms,"actualNativeJoinedEventAnswer":answer,"actualNativeJoinedEventProofComplete":complete,"actualOriginalWorkSourcesRequiredForThisInterpretation":program_roots(&program),"actualUnfinishedNativeQueryCursor":if complete{Value::Null}else{native["checkpoint"].clone()},"actualNativeQueryBlocker":native["blocker"],"actualOriginalMeaningNotSelected":true});g.keep(&receipt)?;joined_proofs.push(receipt);
    if !complete{target_proof_deferred=true;let gap=json!({"actualCandidateTargetPredicate":predicate,"actualOriginalLexicalMeaningCandidates":lexical_witnesses,"actualOriginalCompositionalRoleProgram":program,"actualJoinedEventProofIdentity":proof_digest,"actualCurrentTargetEventProofDeferred":true,"actualOriginalWorkSourcesRequiredForThisInterpretation":program_roots(&program)});g.keep(&gap)?;unresolved.push(gap);continue;}
    let mut matched=false;
    for solution in answer["solutions"].as_array().into_iter().flatten(){
     let bindings=decode::<Bindings>(&solution["bindings"],"native joined event role bindings")?;let Some(event)=bindings.get(&internal).and_then(Value::as_str)else{continue;};
     let projected=wanted.iter().map(|name|bindings.get(name).filter(|v|semantic::variables(v).is_empty()).map(|value|(name.clone(),value.clone()))).collect::<Option<Bindings>>();let Some(projected)=projected else{continue;};
     let Some(witnesses)=solution["evidence"].as_array().filter(|v|v.len()==query_atoms.len())else{continue;};let mut exact=true;
     for (q,witness) in query_atoms.iter().zip(witnesses){let grounded=semantic::substitute_atom(q,&bindings)?;if grounded.validate(true).is_err()||witness["atom"]!=json!(grounded)||witness["belief"].as_str().is_none()||witness["sources"].as_array().is_none_or(Vec::is_empty){exact=false;break;}}
     if !exact{continue;}matched=true;let key=json!([event,predicate,projected,program["actualRoleProgramIdentity"]]).to_string();if !seen.insert(key){continue;}
     let row=json!({"actualOriginalEventQuery":frame,"actualCurrentTargetEvent":event,"actualCandidateTargetPredicate":predicate,"actualMappedTargetRoleValues":mapped,"actualSharedBindings":projected,"actualInternalEventJoinVariableNotOwnerAnswer":internal,"actualCurrentIndependentTargetSourceProofs":witnesses,"actualJoinedEventProofIdentity":proof_digest,"actualExactNativeJoinedBindings":bindings,"actualOriginalLexicalMeaningCandidates":lexical_witnesses,"actualOriginalCompositionalRoleProgram":program,"actualOriginalWorkSourcesRequiredForThisInterpretation":program_roots(&program),"actualAllOriginalArgumentRolesMapped":true,"actualOriginalPolarityPreserved":true,"actualSameGenericGrammaticalTenseConstraint":tense,"actualSourceSpecificGrammaticalFormNotEquated":true,"actualCurrentSemanticIdentityNotEstablished":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
     g.keep(&row)?;readings.push(row);
    }
    if !matched{let gap=json!({"actualCandidateTargetPredicate":predicate,"actualOriginalLexicalMeaningCandidates":lexical_witnesses,"actualOriginalCompositionalRoleProgram":program,"actualJoinedEventProofIdentity":proof_digest,"actualOriginalWorkSourcesRequiredForThisInterpretation":program_roots(&program),"actualCurrentTargetEventProofNotEstablished":true,"actualCurrentTargetProofStatus":answer["status"]});g.keep(&gap)?;unresolved.push(gap);}

   }
  }
  Ok(())
 })();s.total_work=s.total_work.saturating_add(g.work.min(g.cap));
 let search_deferred=match run{Ok(())=>false,Err(e)if e.starts_with("E_RESOURCE")=>true,Err(e)=>return Err(e)};
 let mut lines=acquired_frame::lines(s,language,lemma,&learned);
 for r in &readings{let values=r["actualSharedBindings"].as_object().into_iter().flatten().map(|(role,v)|{
  let labels=roles.iter().filter(|row|row["value"]["var"]==role.as_str()).filter_map(|row|row["originalSourceText"].as_str()).collect::<Vec<_>>().join(" / ");
  format!("{}: {}",if labels.is_empty(){role.as_str()}else{labels.as_str()},v.as_str().map(|name|scoped_subject_label(s,name)).unwrap_or_else(||v.to_string()))
 }).collect::<Vec<_>>();let p=r["actualCandidateTargetPredicate"].as_str().unwrap_or("");
  let content=if values.is_empty(){if language=="de"{"durch das aktuelle originale Ereignis gestützt".into()}else if language=="ja"{"現在の元の出来事の証拠が支持しています".into()}else{"étayé par l’événement original actuel".into()}}else{values.join(", ")};
  let line=if language=="de"{format!("Falls „{lemma}“ hier dem gelernten Rollenprogramm für „{p}“ entspricht: {content}")}else if language=="ja"{format!("「{lemma}」が学習した「{p}」の役割対応を意味する場合：{content}")}else{format!("Si « {lemma} » correspond ici au programme de rôles appris pour « {p} » : {content}")};if !lines.contains(&line){lines.push(line);}
 }
 if lines.is_empty(){return Ok(false);}
 let composed=readings.iter().any(|r|r["actualOriginalCompositionalRoleProgram"]["actualComposedStructuralRolePath"]==true)||learned.iter().any(|r|r["actualOriginalRoleProgram"]["actualComposedStructuralRolePath"]==true);
 lines.push(if composed{if language=="de"{"Die einzelnen Rollenabbildungen wurden unabhängig untersucht; ihre hier zusammengesetzte Verbindung und die konkrete Bedeutungsidentität bleiben unbestätigt."}else if language=="ja"{"個々の役割対応は独立に評価されていますが、ここで組み合わせた対応と今回の意味の同一性は未確認です。"}else{"Les correspondances individuelles ont été évaluées indépendamment ; leur composition ici et l’identité exacte du sens restent non confirmées."}}else if language=="de"{"Die vollständige Rollenabbildung ist an unabhängigen Sprachquellen erprobt, die konkrete Bedeutungsidentität bleibt jedoch unbestätigt."}else if language=="ja"{"役割対応は独立した言語資料で確認されていますが、今回の意味の同一性は未確認です。"}else{"La correspondance complète des rôles a été évaluée sur des sources linguistiques indépendantes ; l’identité exacte du sens dans cette question reste non confirmée."}.into());
 if search_deferred||target_proof_deferred||role_deferred>0||learned_deferred{lines.push(match language{"de"=>"Weitere ursprüngliche Lesarten sind noch nicht vollständig untersucht.","ja"=>"元の解釈の探索には未完了の部分があります。",_=>"La recherche d’autres interprétations de la source reste incomplète."}.into());}
 let mut role_roots=readings.iter().chain(&unresolved).flat_map(|r|program_roots(&r["actualOriginalCompositionalRoleProgram"])).collect::<BTreeSet<_>>();role_roots.extend(learned.iter().flat_map(|r|r["actualOriginalWorkSourcesRequiredForThisInterpretation"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned)));
 s.answers=json!({"status":"source-interlingual-conditional-query","actualOriginalEventQuery":frame,"actualOriginalQueryAtoms":original_atoms,"actualSourceCompositionalInterpretations":readings,"actualJoinedNativeTargetEventProofs":joined_proofs,"actualAcquiredFrameConditionalInterpretations":learned,"actualUnresolvedCompositionalInterpretations":unresolved,"actualOriginalReviewedRoleProgramSourceRoots":role_roots,"actualRoleTransportDeferredSourceExtent":role_deferred,"actualRoleTransportSearchComplete":role_deferred==0,"actualAcquiredFrameEventInterpretationsDeferred":learned_deferred,"actualOriginalSourceInterpretationSearchComplete":!search_deferred&&!target_proof_deferred&&role_deferred==0&&!learned_deferred,"actualReturnedPositiveTargetBindingsIndependentlyWitnessed":true,"semanticTransferQualified":false,"worldFactsAsserted":false,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false,"closureComplete":!search_deferred&&!target_proof_deferred&&role_deferred==0&&!learned_deferred});s.responses.push(json!({"text":lines.join("\n"),"basis":"source-qualified-conditional-compositional-role-program"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}

/// A complete structural mapping of binary clauses is one instance of the
/// same open-inventory program mechanism. Keep the original argument order
/// as an independent incumbent interpretation.
pub(super) fn binary_variants(s:&Interaction,original:&Atom,source:&str,target:&str,grant:&Value,c:&AtomicBool)->Result<(Vec<(Atom,Value)>,u64,usize),String>{
 let reports=s.evidence.reviewed_compositional_role_programs()?;let roles=vec!["nsubj".to_owned(),"obj".to_owned()];
 let mut out=vec![(original.clone(),Value::Null)];if original.arguments.len()!=2||reports.is_empty(){return Ok((out,0,0));}
 let transported=control_language_structure::parallel_argument_runtime::contextual_role_transport(&reports,source,target,&roles,Some(&roles),grant["work"].as_u64().unwrap_or(0)/4,grant["memoryBytes"].as_u64().unwrap_or(64<<20)/8,c)?;
 for program in transported.programs{let mut mapped=vec![Value::Null;2];for edge in program["actualMappedRoleInventory"].as_array().into_iter().flatten(){let from=roles.iter().position(|r|edge["sourceRole"]==r.as_str());let to=roles.iter().position(|r|edge["targetRole"]==r.as_str());let(Some(from),Some(to))=(from,to)else{continue;};mapped[to]=original.arguments[from].clone();}
  if mapped.iter().any(Value::is_null){continue;}let candidate=Atom{predicate:original.predicate.clone(),arguments:mapped,negative:original.negative};out.push((candidate,program));
 }Ok((out,transported.work,transported.deferred))
}
