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
impl Grant{fn take(&mut self,n:u64)->Result<(),String>{self.work=self.work.saturating_add(n);if self.work>self.cap{return Err("E_RESOURCE: original learned event query grant".into());}Ok(())}fn keep(&mut self,v:&Value)->Result<(),String>{self.retained=self.retained.saturating_add(crate::cognition::workspace::serialized_extent(v)?.saturating_mul(4));if self.retained>self.memory{return Err("E_RESOURCE: original learned event query receipt extent".into());}Ok(())}}
fn query(s:&Interaction,q:&Atom,g:&mut Grant)->Result<Value,String>{g.take(1)?;let p=s.knowledge.query(q,s.time)?;let bytes=crate::cognition::workspace::serialized_extent(&p)?;g.take(bytes.div_ceil(64))?;if bytes.saturating_mul(4)>g.memory{return Err("E_RESOURCE: source event proof extent".into());}Ok(p)}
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
 let Some(roles)=frame["roles"].as_array()else{return Ok(false);};if roles.len()<2{return Ok(false);}let Some(tense)=frame["grammaticalTense"].as_str()else{return Ok(false);};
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
 let run=(||->Result<Option<(Vec<Value>,Vec<String>,Vec<Value>)>,String>{
  let mut readings=Vec::new();let mut unresolved=Vec::new();let mut seen=BTreeSet::new();
  for program in programs{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original learned event interpretation".into());}
   let mut mapped=BTreeMap::<String,Value>::new();let mut valid=true;
   for edge in program["actualMappedRoleInventory"].as_array().into_iter().flatten(){let source=edge["sourceRole"].as_str().unwrap_or("");let target=edge["targetRole"].as_str().unwrap_or("");
    let Some(native)=native_target_role(target,"en")else{valid=false;break;};let Some(value)=values.get(source)else{valid=false;break;};if mapped.insert(native,value.clone()).is_some(){valid=false;break;}
   }
   if !valid||mapped.len()!=values.len(){let gap=json!({"actualOriginalCompositionalRoleProgram":program,"actualOriginalRoleTargetRepresentationUnresolved":true,"actualOriginalWorkSourcesRequiredForThisInterpretation":program_roots(&program)});g.keep(&gap)?;unresolved.push(gap);continue;}
   for(predicate,lexical_witnesses)in &lexical{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original learned event interpretation".into());}g.take(1)?;
    let target_event=atom("event_relation",vec![json!({"var":"actual_event"}),json!(predicate)],frame["negative"]==true);let target_relation=query(s,&target_event,&mut g)?;
    if target_relation["closureComplete"]!=true{continue;}let mut matched=false;
    for event_witness in target_relation["positive"].as_array().into_iter().flatten(){
     let Some(event)=event_witness["bindings"]["actual_event"].as_str()else{continue;};
     let direct=query(s,&atom("event_relation",vec![json!(event),json!(predicate)],frame["negative"]==true),&mut g)?;if direct["status"]!="supported"||direct["closureComplete"]!=true{continue;}
     let temporal=query(s,&atom("event_grammatical_tense",vec![json!(event),json!(tense)],false),&mut g)?;if temporal["status"]!="supported"||temporal["closureComplete"]!=true{continue;}
     let mut joins=vec![(Bindings::new(),vec![direct,temporal])];
     for(role,value)in &mapped{let mut next=Vec::new();for(prior,evidence)in joins{let pattern=atom("event_argument",vec![json!(event),json!(role),semantic::substitute(value,&prior)?],false);let proof=query(s,&pattern,&mut g)?;if proof["closureComplete"]!=true{continue;}
       for witness in proof["positive"].as_array().into_iter().flatten(){let actual=decode::<Atom>(&witness["atom"],"original mapped event argument")?;let mut bindings=prior.clone();if !semantic::unify_atom(&pattern,&actual,&mut bindings)?||actual.validate(true).is_err(){continue;}
        let grounded=query(s,&actual,&mut g)?;if grounded["closureComplete"]!=true||grounded["status"]!="supported"{continue;}let mut source=evidence.clone();source.push(grounded);g.keep(&json!([bindings,source]))?;next.push((bindings,source));}
      }joins=next;if joins.is_empty(){break;}}
     for(bindings,evidence)in joins{if !wanted.iter().all(|v|bindings.get(v).is_some_and(|x|semantic::variables(x).is_empty())){continue;}matched=true;let key=json!([event,predicate,bindings,program["actualRoleProgramIdentity"]]).to_string();if !seen.insert(key){continue;}
      let receipt=json!({"actualOriginalEventQuery":frame,"actualCurrentTargetEvent":event,"actualCandidateTargetPredicate":predicate,"actualMappedTargetRoleValues":mapped,"actualSharedBindings":bindings,"actualCurrentIndependentTargetSourceProofs":evidence,"actualOriginalLexicalMeaningCandidates":lexical_witnesses,"actualOriginalCompositionalRoleProgram":program,"actualOriginalWorkSourcesRequiredForThisInterpretation":program_roots(&program),"actualAllOriginalArgumentRolesMapped":true,"actualOriginalPolarityPreserved":true,"actualSameGenericGrammaticalTenseConstraint":tense,"actualSourceSpecificGrammaticalFormNotEquated":true,"actualCurrentSemanticIdentityNotEstablished":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
      g.keep(&receipt)?;readings.push(receipt);
     }
    }
    if !matched{let gap=json!({"actualCandidateTargetPredicate":predicate,"actualOriginalLexicalMeaningCandidates":lexical_witnesses,"actualOriginalCompositionalRoleProgram":program,"actualOriginalWorkSourcesRequiredForThisInterpretation":program_roots(&program),"actualCurrentTargetEventProofNotEstablished":true});g.keep(&gap)?;unresolved.push(gap);}
   }
  }
  if readings.is_empty(){return Ok(None);}let mut lines=Vec::new();for r in &readings{let values=r["actualSharedBindings"].as_object().into_iter().flatten().map(|(role,v)|format!("{role}: {}",v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string()))).collect::<Vec<_>>();let p=r["actualCandidateTargetPredicate"].as_str().unwrap_or("");
   let content=if values.is_empty(){if language=="de"{"durch das aktuelle originale Ereignis gestützt".into()}else if language=="ja"{"現在の元の出来事の証拠が支持しています".into()}else{"étayé par l’événement original actuel".into()}}else{values.join(", ")};
   let line=if language=="de"{format!("Falls „{lemma}“ hier dem gelernten Rollenprogramm für „{p}“ entspricht: {content}")}else if language=="ja"{format!("「{lemma}」が学習した「{p}」の役割対応を意味する場合：{content}")}else{format!("Si « {lemma} » correspond ici au programme de rôles appris pour « {p} » : {content}")};if !lines.contains(&line){lines.push(line);}
  }
  let composed=readings.iter().any(|r|r["actualOriginalCompositionalRoleProgram"]["actualComposedStructuralRolePath"]==true);
  lines.push(if composed{if language=="de"{"Die einzelnen Rollenabbildungen wurden unabhängig untersucht; ihre hier zusammengesetzte Verbindung und die konkrete Bedeutungsidentität bleiben unbestätigt."}else if language=="ja"{"個々の役割対応は独立に評価されていますが、ここで組み合わせた対応と今回の意味の同一性は未確認です。"}else{"Les correspondances individuelles ont été évaluées indépendamment ; leur composition ici et l’identité exacte du sens restent non confirmées."}}else if language=="de"{"Die vollständige Rollenabbildung ist an unabhängigen Sprachquellen erprobt, die konkrete Bedeutungsidentität bleibt jedoch unbestätigt."}else if language=="ja"{"役割対応は独立した言語資料で確認されていますが、今回の意味の同一性は未確認です。"}else{"La correspondance complète des rôles a été évaluée sur des sources linguistiques indépendantes ; l’identité exacte du sens dans cette question reste non confirmée."}.into());
  Ok(Some((readings,lines,unresolved)))
 })();s.total_work=s.total_work.saturating_add(g.work.min(g.cap));
 match run{Ok(Some((readings,lines,unresolved)))=>{let role_roots=readings.iter().chain(&unresolved).flat_map(|r|program_roots(&r["actualOriginalCompositionalRoleProgram"])).collect::<BTreeSet<_>>();s.answers=json!({"status":"source-interlingual-conditional-query","actualOriginalEventQuery":frame,"actualOriginalQueryAtoms":original_atoms,"actualSourceCompositionalInterpretations":readings,"actualUnresolvedCompositionalInterpretations":unresolved,"actualOriginalReviewedRoleProgramSourceRoots":role_roots,"actualRoleTransportDeferredSourceExtent":role_deferred,"actualRoleTransportSearchComplete":role_deferred==0,"semanticTransferQualified":false,"worldFactsAsserted":false,"sourceTruthIndependentlyEstablished":false,"externalEffectsAuthorized":false,"closureComplete":true});s.responses.push(json!({"text":lines.join("\n"),"basis":"source-qualified-conditional-compositional-role-program"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)},Ok(None)=>Ok(false),Err(e)if e.starts_with("E_RESOURCE")=>Ok(false),Err(e)=>Err(e)}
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
