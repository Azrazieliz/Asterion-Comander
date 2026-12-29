//! Ordinary multilingual query candidates can reuse the same acquired
//! native semantic frames that answer English inquiries. Evaluation is
//! conditional on the original reviewed role transport and lexical sense;
//! the original source query and all exact proof dependencies survive.
use super::*;

pub(super) fn evaluate(s:&Interaction,original:&Atom,program:&Value,predicate:&str,lexical:&Value,grant:&Value,c:&AtomicBool)->Result<(Vec<Value>,u64),String>{
 if !program.is_object()||program["actualSourceLanguage"]!=s.language||original.arguments.len()!=2||s.meaning["foreignRoleShape"]["completeSourceCoverage"]!=true||!s.meaning["foreignRoleShape"]["case"].is_null(){return Ok((vec![],0));}
 let source=BTreeMap::from([("nsubj".to_owned(),original.arguments[0].clone()),("obj".to_owned(),original.arguments[1].clone())]);let operator=json!({"act":s.meaning["act"],"negative":original.negative,"excludedBinding":s.meaning["excludedBinding"]});
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(0);if work==0{return Ok((vec![],0));}
 let mut proposal_grant=grant.clone();proposal_grant["work"]=json!(work/2);proposal_grant["memoryBytes"]=json!(memory/2);
 let rows=match joint_meaning::transported_frame_proposals(s,&source,program,predicate,lexical,&operator,&proposal_grant,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>return Ok((vec![],0)),Err(e)=>return Err(e)};
 let proposal_work=rows.iter().filter_map(|r|r["actualLocalWorkConsumed"].as_u64()).max().unwrap_or(0);let mut remaining=work.saturating_sub(proposal_work);let mut extent=0u64;let mut result=Vec::new();let total=rows.len();let mut used=proposal_work;
 for (index,row) in rows.into_iter().enumerate(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: acquired multilingual semantic frame proof".into());}if remaining==0{break;}
  let meaning=&row["meaning"];let Some((native,projection,excluded))=crate::cognition::workspace::meaning_context::alternative_query(s,meaning)?else{continue;};let mut local=grant.clone();let share=(remaining/(total-index)as u64).max(1);local["work"]=json!(share);local["memoryBytes"]=json!(memory.saturating_sub(extent));
  let proof=crate::cognition::workspace::query::execute(&s.knowledge,&native,s.time,None,&local,projection,excluded.as_ref(),c)?;
  let consumed=proof["progress"]["workThisGrant"].as_u64().unwrap_or(share);remaining=remaining.saturating_sub(consumed);used=used.saturating_add(consumed);
  let answer=&proof["answer"];let complete=proof["complete"]==true&&answer["closureComplete"]==true;let mut surfaces=Vec::new();let mut verified_bindings=Vec::new();
  if complete&&answer["status"]=="supported"{for solution in answer["solutions"].as_array().into_iter().flatten(){let Ok(bind)=decode::<Bindings>(&solution["bindings"],"original independently evaluated transferred frame bindings")else{continue;};let grounded=semantic::substitute_atom(original,&bind)?;if grounded.validate(true).is_err(){continue;}verified_bindings.push(solution["bindings"].clone());if let Some(surface)=foreign_roles::render_reply_atom(s,&grounded,&local,c)?{surfaces.push(surface);}}}
  let roots=row["actualSourceFrameRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).chain(compositional::program_roots(program)).collect::<BTreeSet<_>>();
  let record=json!({"actualOriginalForeignAtom":original,"actualOriginalForeignSource":s.source,"actualOriginalForeignSourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"actualOriginalForeignRoleScope":s.meaning["foreignRoleShape"],"actualCandidateEnglishLexicalConcept":predicate,"actualAcquiredSemanticFrameProposal":row,"actualCandidateNativeQuery":meaning,"actualOriginalRoleProgram":program,"actualSeparateNativeQueryProof":answer,"actualIndependentCurrentTargetProofComplete":complete,"actualOriginalUnfinishedProofCursor":if complete{Value::Null}else{proof["checkpoint"].clone()},"actualIndependentCurrentTargetProofBlocker":proof["blocker"],"actualVerifiedOriginalSourceVariableBindings":verified_bindings,"actualOriginalForeignSurfaceRealizations":surfaces,"actualOriginalWorkSourcesRequiredForThisInterpretation":roots,"actualConditionalReadingOnly":true,"actualOriginalMeaningNotSelected":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
  extent=extent.saturating_add(crate::cognition::workspace::serialized_extent(&record)?.saturating_mul(8));if extent>memory/4{break;}result.push(record);
 }
 Ok((result,used))
}

pub(super) fn lines(s:&Interaction,language:&str,lemma:&str,rows:&[Value])->Vec<String>{
 let mut out=Vec::new();for row in rows.iter().filter(|r|r["actualIndependentCurrentTargetProofComplete"]==true){
  let predicate=row["actualCandidateEnglishLexicalConcept"].as_str().unwrap_or("");let proof=&row["actualSeparateNativeQueryProof"];let status=proof["status"].as_str().unwrap_or("unknown");if !matches!(status,"supported"|"refuted"|"inconsistent"){continue;}
  let surfaces=row["actualOriginalForeignSurfaceRealizations"].as_array().into_iter().flatten().filter_map(|v|v["text"].as_str()).collect::<BTreeSet<_>>();let bindings=row["actualVerifiedOriginalSourceVariableBindings"].as_array().into_iter().flatten().flat_map(|b|b.as_object().into_iter().flatten().filter_map(|(_,v)|v.as_str())).map(|v|scoped_subject_label(s,v)).collect::<BTreeSet<_>>();
  let content=if !surfaces.is_empty(){surfaces.into_iter().collect::<Vec<_>>().join(" ")}else if !bindings.is_empty(){bindings.into_iter().collect::<Vec<_>>().join(", ")}else{match(language,status){("de","supported")=>"durch die Quellen gestützt",("de","refuted")=>"durch die Quellen widerlegt",("de",_)=>"widersprüchliche Belege",("fr","supported")=>"étayé par les sources",("fr","refuted")=>"contredit par les sources",("fr",_)=>"preuves contradictoires",("ja","supported")=>"根拠に支持されています",("ja","refuted")=>"根拠によって反証されています",("ja",_)=>"根拠が矛盾しています",(_,"supported")=>"supported by evidence",(_,"refuted")=>"contradicted by evidence",_=>"conflicting evidence"}.to_owned()};
  let text=match language{"fr"=>format!("Si « {lemma} » désigne ici le sens appris de « {predicate} », l’analyse des relations donne : {content}."),"de"=>format!("Wenn „{lemma}“ hier dem erlernten Sinn von „{predicate}“ entspricht, ergibt die Beziehungsanalyse: {content}."),"ja"=>format!("「{lemma}」が学習済みの「{predicate}」の意味に対応する場合、関係の分析結果は：{content}。"),_=>format!("If ‘{lemma}’ has the acquired meaning of ‘{predicate}’ here, the relation analysis gives: {content}.")};if !out.contains(&text){out.push(text);}
 }out
}
