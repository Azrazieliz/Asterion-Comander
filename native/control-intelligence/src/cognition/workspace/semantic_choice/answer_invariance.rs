//! General skeptical reasoning over complete independently replayed source
//! meanings. A common proof is not a choice of intended interpretation.
//! Distinct query scopes and bindings are evaluated independently.
use super::*;
pub(super) fn candidate(meaning:&Value)->Option<(Vec<Atom>,BTreeSet<String>,query::Projection)>{
 let m=meaning.as_object()?;
 // Never discard richer semantic operators or unrepresented restrictions
 // to get an apparently common answer from a flattened atom list.
 if m.keys().any(|k|!matches!(k.as_str(),"act"|"atoms"|"excludedBinding"|"composition"|"sourceRoleParticipants"|"sourceOwnerLexicalEvidence"|"coordination"))||!meaning["composition"].is_null()&&!matches!(meaning["composition"].as_str(),Some("relational-discourse/1"|"asterion.control.open-dialogue-frame/1")){return None;}
 if !meaning["coordination"].is_null()&&meaning["coordination"]!="conjunction"{return None;}let rows=atoms(meaning).ok()?;if rows.is_empty()||rows.iter().any(|a|a.validate(false).is_err()){return None;}
 let projection=match meaning["act"].as_str()?{"query"=>query::Projection::Bindings,"count-query"=>query::Projection::DistinctCount,"alternative-query"=>query::Projection::GroundedAlternatives,_=>return None};
 if query::validate_exclusion(&rows,meaning.get("excludedBinding").filter(|v|!v.is_null())).is_err(){return None;}
 let vars=rows.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
 if projection==query::Projection::DistinctCount&&vars.is_empty()||projection==query::Projection::GroundedAlternatives&&!vars.is_empty(){return None;}Some((rows,vars,projection))
}
fn language(s:&Interaction,readings:&[Value])->String{if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){return s.language.clone();}let known=readings.iter().filter_map(|row|{let proof=&row["interpretation"];proof["tree"]["nodes"].as_array()?.iter().find(|r|r["id"]==proof["tree"]["root"]).and_then(|n|n["features"]["language"].as_str())}).collect::<BTreeSet<_>>();if known.len()==1{known.first().unwrap().to_string()}else{"en".into()}}
fn tuple_map(proof:&Value,vars:&BTreeSet<String>)->Option<BTreeMap<String,Value>>{
 if proof["status"]!="supported"||proof["closureComplete"]!=true||proof["absenceIsFalse"]!=false||!proof["conflicts"].as_array().is_some_and(Vec::is_empty){return None;}
 let conjuncts=proof["conjuncts"].as_array()?;if conjuncts.iter().any(|r|!r["conditional"].as_array().is_some_and(Vec::is_empty)){return None;}
 let mut values=BTreeMap::new();for row in proof["solutions"].as_array()?{
  let b=row["bindings"].as_object()?;if b.len()!=vars.len()||vars.iter().any(|k|b.get(k).is_none_or(|v|!semantic::variables(v).is_empty())){return None;}
  let witnesses=row["evidence"].as_array()?;if witnesses.len()!=conjuncts.len()||witnesses.iter().any(|p|p["sources"].as_array().is_none_or(Vec::is_empty)||!p["belief"].is_string()){return None;}
  let tuple=json!(b);values.entry(tuple.to_string()).or_insert(tuple);
 }if values.is_empty(){None}else{Some(values)}
}
fn grounded_status(proof:&Value)->Option<&str>{
 if proof["closureComplete"]!=true||proof["absenceIsFalse"]!=false{return None;}
 let rows=proof["conjuncts"].as_array().or_else(||proof["alternatives"].as_array())?;
 if rows.iter().any(|r|!r["conditional"].as_array().is_some_and(Vec::is_empty)||r["status"]=="inconsistent"){return None;}
 let status=proof["status"].as_str()?;if !matches!(status,"supported"|"refuted"){return None;}
 Some(status)
}
fn tuple_label(s:&Interaction,tuple:&Value)->String{let Some(row)=tuple.as_object()else{return String::new();};row.iter().map(|(key,value)|{let name=value.as_str().map(|v|dialogue::scoped_subject_label(s,v)).unwrap_or_else(||value.to_string());if row.len()==1{name}else{format!("{key}: {name}")}}).collect::<Vec<_>>().join("; ")}
pub(super) fn original_roots(v:&Value,out:&mut BTreeSet<String>,memory:u64,cancel:&AtomicBool)->Result<(),String>{
 let mut agenda=vec![v];let mut bytes=out.iter().map(|r|r.len()as u64+64).sum::<u64>();while let Some(v)=agenda.pop(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original meaning provenance".into());}match v{
  Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"source"|"sourceRoot"|"originalSource"|"utteranceSource"|"originalLexicalSourceRoot"|"confirmationSource"){if let Some(id)=v.as_str(){if !id.is_empty()&&out.insert(id.into()){bytes=bytes.saturating_add(id.len()as u64+64);}}}else if matches!(k.as_str(),"sourceRoots"|"sources"|"referenceSources"|"sourceWorks"|"actualOriginalContextSenseSources"|"actualOriginalLexicalOriginSources"|"actualOriginalSenseSourceRoots"|"fitSources"|"heldoutSources"){for id in v.as_array().into_iter().flatten().filter_map(Value::as_str){if out.insert(id.into()){bytes=bytes.saturating_add(id.len()as u64+64);}}}else{agenda.push(v);}},
  Value::Array(a)=>agenda.extend(a.iter()),_=>{}
 }if bytes.saturating_add((agenda.len()as u64).saturating_mul(16))>memory{return Err("E_RESOURCE: complete original meaning provenance".into());}}
 Ok(())
}

fn stance(language:&str,status:&str)->&'static str{match(language,status){("fr","supported")=>"étayé",("fr","refuted")=>"contredit",("fr","inconsistent")=>"sources contradictoires",("fr",_)=>"non établi",("de","supported")=>"belegt",("de","refuted")=>"widerlegt",("de","inconsistent")=>"widersprüchliche Belege",("de",_)=>"nicht belegt",("ja","supported")=>"根拠あり",("ja","refuted")=>"反証あり",("ja","inconsistent")=>"根拠が矛盾",("ja",_)=>"未確定",(_,"supported")=>"supported",(_,"refuted")=>"contradicted",(_,"inconsistent")=>"conflicting evidence",_=>"not established"}}
fn semantic_key(meaning:&Value)->Result<String,String>{let Some((mut atoms,_,_))=candidate(meaning)else{return Err("E_SCOPE: original read-only meaning not independently composable".into());};atoms.sort_by_key(Atom::key);atoms.dedup();let mut original=dialogue::original_semantic_signature(meaning);if let Some(row)=original.as_object_mut(){row.remove("atoms");}digest("control.source-invariant-query-operator",&json!([meaning["act"],atoms,meaning["excludedBinding"],original]))}
fn insert_reading(groups:&mut BTreeMap<String,Value>,meaning:&Value,reading:&Value)->Result<(),String>{let key=semantic_key(meaning)?;let original_digest=digest("control.acquired-choice-meaning",meaning)?;let entry=groups.entry(key).or_insert_with(||json!({"meaningDigest":original_digest,"meaning":meaning,"interpretation":reading,"equivalentOriginalMeaningReadings":[]}));
 let Some(rows)=entry["equivalentOriginalMeaningReadings"].as_array_mut()else{return Err("E_SCOPE: original equivalent source readings".into());};rows.push(json!({"meaningDigest":original_digest,"originalReading":reading}));Ok(())}
fn initial(s:&Interaction,result:&Value)->Result<Vec<Value>,String>{
 if result["state"]!="ambiguous"||result["completeSearch"]!=true||!s.knowledge.complete(){return Ok(vec![]);}
 let Some(readings)=result["interpretations"].as_array()else{return Ok(vec![]);};if readings.len()<2{return Ok(vec![]);}
 let mut unique=BTreeMap::new();for reading in readings{
  if reading["surfaceReplayed"]!=true&&reading["editorialReplay"]["originalRestored"]!=true{return Ok(vec![]);}
  let meaning=&reading["meaning"];if candidate(meaning).is_none(){return Ok(vec![]);}insert_reading(&mut unique,meaning,reading)?;
 }
 Ok(unique.into_values().collect())
}
pub(super) fn evaluate_assessed(s:&mut Interaction,readings:&[Value],grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if readings.len()<2||!s.knowledge.complete()||crate::cognition::workspace::serialized_extent(&readings)?.saturating_mul(8)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{return Ok(None);}
 let mut groups=BTreeMap::new();for row in readings{if row["independentlyAssessedFrame"]!=true||!row["sourceSemanticHypothesis"].is_object()||row["ownerConfirmedLexicalRoleEvidence"].as_array().is_none()||row["ownerConfirmedLexicalRoleEvidence"].as_array().is_some_and(Vec::is_empty)&&row["sourceSemanticHypothesis"]["allLexicalValuesSourceGrounded"]!=true||candidate(&row["meaning"]).is_none(){return Ok(None);}insert_reading(&mut groups,&row["meaning"],row)?;}
 evaluate_readings(s,groups.into_values().collect(),grant,cancel)
}
pub(super) fn evaluate_structural(s:&mut Interaction,proposals:&[Value],grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if proposals.len()<2||!s.knowledge.complete()||crate::cognition::workspace::serialized_extent(&proposals)?.saturating_mul(8)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{return Ok(None);}
 let mut groups=BTreeMap::new();for row in proposals{
  let meaning=&row["meaning"];if row["completeSourceCoverage"]!=true||row["lexicalEvidence"]["sourceAttestedVerb"]!=true&&row["sourceClauseEvidence"].as_array().is_none_or(Vec::is_empty)||candidate(meaning).is_none(){return Ok(None);}
  // Full original structural admission was independently established by
  // open_dialogue. Keep that evidence type distinct from grammar replay.
  insert_reading(&mut groups,meaning,&json!({"meaning":meaning,"actualIndependentSourceStructuralWitness":row,"independentCompleteStructuralAdmission":true,"surfaceReplayed":false}))?;
 }
 evaluate_readings(s,groups.into_values().collect(),grant,cancel)
}
pub(super) fn evaluate(s:&mut Interaction,result:&Value,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if crate::cognition::workspace::serialized_extent(result)?.saturating_mul(8)>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/4{return Ok(None);}let readings=initial(s,result)?;evaluate_readings(s,readings,grant,cancel)
}
pub(super) fn common_result(readings:&[Value],vars:&BTreeSet<String>,projection:query::Projection)->(Value,bool){
 if readings.is_empty(){return(Value::Null,false);}
 let all_complete=readings.iter().all(|r|r["actualIndependentProof"].is_object());
 let mut common=Value::Null;
 if all_complete{
  if readings.len()==1&&readings[0]["actualIndependentProof"]["status"]=="unknown"{common=json!({"kind":"equivalent-source-meaning-unresolved-proof","meaningNotSelected":true});}
  if projection==query::Projection::GroundedAlternatives{
   let arms=readings.iter().map(|r|{let proof=&r["actualIndependentProof"];if proof["closureComplete"]!=true||proof["absenceIsFalse"]!=false{return None;}let mut values=BTreeMap::new();for row in proof["alternatives"].as_array()?{let a=row.get("query").filter(|v|v.is_object()).or_else(||row.get("atom"))?;if !matches!(row["status"].as_str(),Some("supported"|"refuted"))||!row["conditional"].as_array().is_some_and(Vec::is_empty){return None;}values.insert(a.to_string(),json!({"actualOriginalAlternative":a,"status":row["status"]}));}(!values.is_empty()).then_some(values)}).collect::<Option<Vec<_>>>();
   if let Some(arms)=arms{if arms.windows(2).all(|p|p[0]==p[1]){common=json!({"kind":"grounded-alternative-outcomes","actualSharedAlternativeOutcomes":arms[0].values().collect::<Vec<_>>(),"actualOriginalAlternativeScopesUnchanged":true});}}
  }else if vars.is_empty(){let statuses=readings.iter().map(|r|grounded_status(&r["actualIndependentProof"])).collect::<Option<Vec<_>>>();if let Some(statuses)=statuses{if statuses.windows(2).all(|p|p[0]==p[1]){common=json!({"kind":"grounded","commonStatus":statuses[0]});}}}
  else if projection==query::Projection::DistinctCount{
   let counts=readings.iter().map(|r|{let p=&r["actualIndependentProof"];tuple_map(p,vars)?;if p["aggregate"]["verifiedMatchesOnly"]!=true{return None;}p["aggregate"]["count"].as_u64()}).collect::<Option<Vec<_>>>();if let Some(counts)=counts{if counts.windows(2).all(|p|p[0]==p[1]){common=json!({"kind":"verified-match-count","count":counts[0],"worldPopulationNotEstablished":true});}}
  }else if let Some(sets)=readings.iter().map(|r|tuple_map(&r["actualIndependentProof"],vars)).collect::<Option<Vec<_>>>(){
   let all_equal=sets.windows(2).all(|v|v[0]==v[1]);let mut intersection=sets[0].clone();for set in sets.iter().skip(1){intersection.retain(|k,_|set.contains_key(k));}
   if !intersection.is_empty(){common=json!({"kind":"common-supported-bindings","actualSharedBindingTuples":intersection.into_values().collect::<Vec<_>>(),"allCurrentSupportedSetsEqual":all_equal,"worldPopulationNotEstablished":true});}
  }
 }
 (common,all_complete)
}
fn evaluate_readings(s:&mut Interaction,mut readings:Vec<Value>,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if readings.is_empty(){return Ok(None);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let work=grant["work"].as_u64().unwrap_or(10000);if work==0{return Ok(None);}
 let (first,vars,projection)=candidate(&readings[0]["meaning"]).unwrap();let _=first;
 if readings.iter().any(|r|candidate(&r["meaning"]).is_none_or(|(_,v,p)|v!=vars||p!=projection)){return Ok(None);}
 let lang=language(s,&readings);let mut used=0u64;
 // Compile each exact original source scope once. Retained portfolios use
 // that already independently source-qualified canonical query, never
 // reinterpret an old question as the current correction utterance.
 if work<readings.len()as u64{return Ok(None);}
 for row in &mut readings{if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: original complete ambiguity scope".into());}let Some((queries,canonical_projection,excluded))=super::super::meaning_context::alternative_query(s,&row["meaning"])?else{return Ok(None);};if canonical_projection!=projection{return Ok(None);}row["actualCanonicalOriginalQuery"]=super::retained_ambiguity::canonical_scope(s,row,&queries,excluded.as_ref())?;used=used.saturating_add(1);}
 let mut proof_bytes=crate::cognition::workspace::serialized_extent(&readings)?.saturating_mul(8);if proof_bytes>memory/4{return Ok(None);}
 // Fair renewable advancement over all admitted meanings. A completed
 // branch frees its working cursor; unused grant is available to other
 // branches. No fixed count of meanings, atoms or proof steps.
 let mut pending=(0..readings.len()).collect::<Vec<_>>();while !pending.is_empty()&&used<work{
  let round_start=used;let mut next=Vec::new();let remaining_count=pending.len();
  for (position,index) in pending.into_iter().enumerate(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: source meaning ambiguity proof".into());}let row=&mut readings[index];let remaining=work.saturating_sub(used);if remaining==0{next.push(index);continue;}
   let queries=decode::<Vec<Atom>>(&row["actualCanonicalOriginalQuery"]["body"]["atoms"],"canonical original meaning branch")?;let excluded=row["actualCanonicalOriginalQuery"]["body"].get("excludedBinding").filter(|v|!v.is_null());
   let mut local=grant.clone();let share=(remaining/(remaining_count-position)as u64).max(1);local["work"]=json!(share);local["memoryBytes"]=json!(memory.saturating_sub(proof_bytes));
   let checkpoint=row.get("actualOriginalProofContinuation").filter(|v|v.is_object());let prior_bytes=checkpoint.map(crate::cognition::workspace::serialized_extent).transpose()?.unwrap_or(0).saturating_mul(8);
   let proof=query::execute(&s.knowledge,&queries,s.time,checkpoint,&local,projection,excluded,cancel)?;used=used.saturating_add(proof["progress"]["workThisGrant"].as_u64().unwrap_or(0));proof_bytes=proof_bytes.saturating_sub(prior_bytes);
   if let Some(record)=row.as_object_mut(){record.remove("actualOriginalProofContinuation");record.remove("proofIncomplete");}
   if proof["complete"]==true&&proof["answer"]["closureComplete"]==true{let answer=&proof["answer"];proof_bytes=proof_bytes.saturating_add(crate::cognition::workspace::serialized_extent(answer)?.saturating_mul(8));if proof_bytes>memory/4{return Ok(None);}row["actualIndependentProof"]=answer.clone();}
   else{row["proofIncomplete"]=json!(true);row["actualOriginalProofBlocker"]=proof["blocker"].clone();let saved=&proof["checkpoint"];let bytes=crate::cognition::workspace::serialized_extent(saved)?.saturating_mul(8);if proof_bytes.saturating_add(bytes)>memory/4{return Ok(None);}proof_bytes=proof_bytes.saturating_add(bytes);row["actualOriginalProofContinuation"]=saved.clone();next.push(index);}
  }
  pending=next;if used==round_start{break;}
 }
 for index in &pending{readings[*index]["proofIncomplete"]=json!(true);}

 let (common,all_complete)=common_result(&readings,&vars,projection);
 if let Err(e)=super::retained_ambiguity::remember_current(s,&readings,&common,all_complete,&lang,memory,cancel){if !e.starts_with("E_RESOURCE"){return Err(e);}}
 if !common.is_null(){
  let content=match common["kind"].as_str().unwrap_or(""){
   "equivalent-source-meaning-unresolved-proof"=>match lang.as_str(){"fr"=>"Les interprétations expriment la même demande, mais les preuves actuelles ne suffisent pas à établir la réponse.".into(),"de"=>"Die Lesarten ergeben dieselbe Frage, doch die aktuellen Belege reichen für eine Antwort nicht aus.".into(),"ja"=>"各解釈は同じ質問ですが、現在の根拠では回答を確定できません。".into(),_=>"The readings agree on the question, but I don't have sufficient evidence to establish its answer.".into()},
   "grounded"=>{let status=common["commonStatus"].as_str().unwrap_or("unknown");match(lang.as_str(),status){("fr","supported")=>"Les preuves soutiennent la conclusion dans toutes les interprétations retenues.".into(),("fr",_)=>"Les preuves contredisent la conclusion dans toutes les interprétations retenues.".into(),("de","supported")=>"Die Belege bestätigen die Schlussfolgerung in allen Lesarten.".into(),("de",_)=>"Die Belege widerlegen die Schlussfolgerung in allen Lesarten.".into(),("ja","supported")=>"どの解釈でも結論は根拠に支持されています。".into(),("ja",_)=>"どの解釈でも結論は反証されています。".into(),(_,"supported")=>"The evidence supports the conclusion under every admitted reading.".into(),_=>"The evidence contradicts the conclusion under every admitted reading.".into()}},
   "grounded-alternative-outcomes"=>{let arms=common["actualSharedAlternativeOutcomes"].as_array().into_iter().flatten().map(|r|{let meaning=json!({"act":"query","atoms":[r["actualOriginalAlternative"]]});format!("{}: {}",super::label(&meaning).unwrap_or_else(|_|r["actualOriginalAlternative"].to_string()),stance(&lang,r["status"].as_str().unwrap_or("unknown")))}).collect::<Vec<_>>().join("; ");match lang.as_str(){"fr"=>format!("Les alternatives vérifiées donnent les mêmes résultats : {arms}."),"de"=>format!("Die überprüften Alternativen ergeben dieselben Resultate: {arms}."),"ja"=>format!("確認できた選択肢の結果は同じです：{arms}。"),_=>format!("The verified alternatives have the same results: {arms}.")}},
   "verified-match-count"=>{let n=common["count"].as_u64().unwrap_or(0);match lang.as_str(){"fr"=>format!("Les interprétations donnent toutes {n} correspondance(s) vérifiée(s), sans établir un nombre exhaustif."),"de"=>format!("Alle Lesarten ergeben {n} belegte Übereinstimmungen, aber keine vollständige Gesamtzahl."),"ja"=>format!("どの解釈でも確認できる一致は{n}件です。総数はそれだけでは確定しません。"),_=>format!("Every reading has {n} verified matches. That is not an exhaustive population count.")}},
   _=>{let labels=common["actualSharedBindingTuples"].as_array().into_iter().flatten().map(|v|tuple_label(s,v)).collect::<Vec<_>>().join(", ");match lang.as_str(){"fr"=>format!("Toutes les interprétations étayent ces réponses : {labels}. D'autres réponses restent possibles."),"de"=>format!("Alle Lesarten stützen diese Antworten: {labels}. Weitere Antworten bleiben möglich."),"ja"=>format!("すべての解釈で支持される回答は：{labels}。ほかの回答もあり得ます。"),_=>format!("Every admitted reading supports: {labels}. Other answers may still be possible.")}}
  };
  let note=match lang.as_str(){"fr"=>" Je n'ai pas supposé laquelle vous vouliez dire.","de"=>" Ich habe dabei keine Lesart als deine Absicht vorausgesetzt.","ja"=>"どの解釈を意図したかは仮定していません。",_=>" I haven't assumed which reading you intended."};
  let mut roots=BTreeSet::from([s.source.clone()]);for r in &readings{for original in r["equivalentOriginalMeaningReadings"].as_array().into_iter().flatten(){let original=&original["originalReading"];original_roots(original,&mut roots,memory/4,cancel)?;roots.extend(original["evidence"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));let acquired=&original["sourceSemanticHypothesis"];for key in ["sourceRoots","sourceWorks"]{roots.extend(acquired[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}for role in acquired["resolvedRoles"].as_array().into_iter().flatten(){roots.extend(role["lexicalEvidence"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}roots.extend(r["interpretation"]["evidence"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));for fields in ["conjuncts","alternatives"]{for sub in r["actualIndependentProof"][fields].as_array().into_iter().flatten(){for k in ["positive","negative","conditional"]{roots.extend(sub[k].as_array().into_iter().flatten().flat_map(|w|w["sources"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned));}}}}
  s.meaning=json!({"act":"source-meaning-invariant-query","originalUtteranceSource":s.source,"possibleOriginalMeanings":readings.iter().map(|r|&r["meaning"]).collect::<Vec<_>>(),"sourceRoots":roots,"intendedMeaningSelected":false,"externalEffectsAuthorized":false});
  s.answers=json!({"status":"meaning-independent-answer","commonVerifiedResult":common,"independentOriginalMeaningProofs":readings,"allAdmittedReadingsEvaluated":true,"closureComplete":true,"absenceIsFalse":false,"intendedMeaningEstablished":false,"worldFactsAsserted":false,"sourceRoots":roots,"externalEffectsAuthorized":false});s.responses.push(json!({"text":format!("{content}{note}"),"basis":"exact-independent-source-meaning-proofs"}));s.language=lang;s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"language.meaning-invariant-source-answer",used.max(1),Some(true),Value::Null);return Ok(Some(json!({"invariantAnswerDelivered":true})));
 }
 // Conditional cases can inform the owner while preserving the original
 // pending choice. Never label an incomplete branch false.
 let mut cases=Vec::new();let mut useful=false;let mut case_bytes=0u64;
 for row in &readings{let proof=&row["actualIndependentProof"];let status=proof["status"].as_str().unwrap_or("unknown");let content=if vars.is_empty(){if grounded_status(proof).is_some(){useful=true;}stance(&lang,status).to_owned()}else if let Some(set)=tuple_map(proof,&vars){useful=true;set.values().map(|v|tuple_label(s,v)).collect::<Vec<_>>().join(", ")}else{stance(&lang,status).to_owned()};
  let case=json!({"meaningDigest":row["meaningDigest"],"actualProofStatus":status,"content":content,"proofIncomplete":row["proofIncomplete"],"actualIndependentProof":proof,"actualOriginalProofContinuation":row["actualOriginalProofContinuation"],"actualOriginalProofBlocker":row["actualOriginalProofBlocker"]});case_bytes=case_bytes.saturating_add(crate::cognition::workspace::serialized_extent(&case)?.saturating_mul(8));if case_bytes>memory/4{return Ok(None);}cases.push(case);
 }
 if !useful{s.total_work=s.total_work.saturating_add(used);return Ok(None);}experience(s,"language.meaning-conditional-source-answer",used.max(1),None,Value::Null);Ok(Some(json!({"invariantAnswerDelivered":false,"language":lang,"conditionalCases":cases,"allAdmittedReadingsEvaluated":all_complete,"meaningNotSelected":true,"externalEffectsAuthorized":false})))
}
