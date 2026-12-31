//! An ordinary grammatical correction can change the intended question,
//! rather than world knowledge. Exact prior inquiry variables, original
//! projection and all unrelated constraints survive. A fragment that could
//! instead supply a corrected answer remains an explicit owner choice.
use super::*;
#[path="pragmatic_revision/continuation.rs"] mod continuation;
#[path="pragmatic_revision/continuation_cursor.rs"] mod continuation_cursor;
#[path="pragmatic_revision/query_delta.rs"] mod query_delta;
#[path="pragmatic_revision/contrast_delta.rs"] mod contrast_delta;
const FIELD:&str="pendingPragmaticQuestionRepair";
const SCHEMA:&str="asterion.control.source-pragmatic-inquiry-repair/1";
fn record_digest(row:&Value)->Result<String,String>{let mut r=row.clone();r.as_object_mut().map(|m|m.remove("digest"));digest("control.source-pragmatic-inquiry-repair",&r)}
fn seal(mut row:Value)->Result<Value,String>{row["digest"]=json!(record_digest(&row)?);Ok(row)}
fn live_scope(s:&Interaction)->Option<&str>{super::super::super::meaning_context::ephemeral_elysium_context(s)}
fn owner_source(s:&Interaction,source:&str)->bool{super::super::super::meaning_context::contextual_owner_source(s,source)}
fn scoped_seal(s:&Interaction,mut row:Value)->Result<Value,String>{if let Some(lease)=live_scope(s){row["actualEphemeralElysiumInquiryRepairLease"]=json!(lease);row["actualEphemeralReadOnlyInquiryRepair"]=json!(true);}seal(row)}
fn valid(s:&Interaction,row:&Value)->bool{
 let scope=if let Some(lease)=live_scope(s){row["actualEphemeralElysiumInquiryRepairLease"]==lease&&row["actualEphemeralReadOnlyInquiryRepair"]==true}else{row["actualEphemeralReadOnlyInquiryRepair"]!=true&&row["actualEphemeralElysiumInquiryRepairLease"].is_null()};
 scope&&row["schema"]==SCHEMA&&row["digest"].as_str()==record_digest(row).ok().as_deref()&&row["source"].as_str().is_some_and(|r|owner_source(s,r))&&row["sourceText"].as_str().is_some_and(|t|row["sourceSha256"]==asterion_store::persistence::hash(t.as_bytes()))
}
fn span(n:&Value)->Option<(usize,usize)>{Some((n["byteSpan"][0].as_u64()?.try_into().ok()?,n["byteSpan"][1].as_u64()?.try_into().ok()?))}
fn language_models<'a>(language:&str,memory:u64)->Result<Option<(&'a control_language_structure::StructureModel,Option<&'a control_language_structure::multilingual_pack::Pack>)>,String>{
 if language=="en"{return match control_language_structure::embedded::model(memory){Ok(m)=>Ok(Some((m,None))),Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),Err(e)=>Err(e)};}
 match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(p))=>Ok(Some((&p.model,Some(p)))),Ok(None)=>Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>Ok(None),Err(e)=>Err(e)}
}
fn lexical_operator(language:&str,word:&str,kind:&str,memory:u64,c:&AtomicBool)->Result<Vec<Value>,String>{
 let seeds=if kind=="intent"{vec![("mean","v"),("intend","v"),("refer","v"),("signify","v")]}else{vec![("correction","n"),("rectification","n"),("revision","n"),("actually","r"),("rather","r"),("in fact","r"),("no","r")]};
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut concepts=BTreeSet::new();
 for (w,p) in seeds{concepts.extend(english.original_candidates(w,p,c)?.into_keys());}
 if language=="en"{let mut out=vec![];for p in if kind=="intent"{vec!["v"]}else{vec!["r","n"]}{for id in english.original_candidates(word,p,c)?.into_keys().filter(|v|concepts.contains(v)){if let Some(row)=english.original_concept(&id,c)?{out.push(row);}}}return Ok(out);}
 let mut foreign=control_language_structure::interlingual_bank::Bank::new(memory/2);
 Ok(foreign.english_senses(language,word,if kind=="intent"{Some("VERB")}else{None},c)?.into_iter().filter(|v|v["englishSourceSynset"].as_str().is_some_and(|id|concepts.contains(id))).collect())
}
fn owner_subject(node:&Value,language:&str,pack:Option<&control_language_structure::multilingual_pack::Pack>)->bool{
 if node["partOfSpeech"]!="PRON"{return false;}if language=="en"{return node["tag"].as_str().is_some_and(|t|t.contains("Person=1"));}
 pack.is_some_and(|p|super::super::multilingual_references::participant(node,&p.surface)==Some("owner"))
}
fn nominal_shape(text:&str,graph:&Value)->Option<Value>{
 let nodes=graph["tokens"].as_array()?;let roots=nodes.iter().filter(|n|n["head"]==0&&n["partOfSpeech"]!="PUNCT").collect::<Vec<_>>();let [root]=roots.as_slice()else{return None;};
 if !matches!(root["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"ADJ"|"NUM")){return None;}
 let root_id=root["id"].as_u64()?;let mut remaining=BTreeSet::from([root_id]);
 loop{let previous=remaining.clone();for n in nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|h|previous.contains(&h))){if matches!(n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or(""),"det"|"amod"|"compound"|"flat"|"fixed"|"nmod"|"case"|"nummod"|"punct"){remaining.insert(n["id"].as_u64()?);}}if previous==remaining{break;}}
 if nodes.iter().any(|n|n["partOfSpeech"]!="PUNCT"&&n["id"].as_u64().is_none_or(|i|!remaining.contains(&i))){return None;}
 let mut members=nodes.iter().filter(|n|n["partOfSpeech"]!="PUNCT").map(|n|Some((span(n)?,n))).collect::<Option<Vec<_>>>()?;members.sort_by_key(|r|r.0.0);
 let start=members.first()?.0.0;let end=members.last()?.0.1;if members.windows(2).any(|p|text.get(p[0].0.1..p[1].0.0).is_none_or(|x|!x.chars().all(char::is_whitespace))){return None;}
 if text.get(..start)?.trim().len()>0||text.get(end..)?.trim_matches(|ch:char|ch.is_whitespace()||matches!(ch,'.'|'!'|'?'|'。'|'！'|'？')).len()>0{return None;}
 Some(json!({"actualOriginalFragmentText":text.get(start..end)?,"actualOriginalLocalFragmentSpan":[start,end],"actualOriginalFragmentRoot":root,"actualOriginalCompleteNominalStructure":graph,"allOriginalFragmentTokensCovered":true}))
}
fn repair_fragment(s:&Interaction,language:&str,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let Some((model,pack))=language_models(language,memory)?else{return Ok(None);};
 let mut scopes=vec![];
 if let Some(marker)=super::factorized_marker(s,language,grant,c)?{if let Some(at)=marker["originalDelimitedScopeStart"].as_u64(){scopes.push((at as usize,s.text.len(),marker,"repair"));}}
 else{
  // No punctuation convention is necessary when actual source syntax
  // identifies a detached discourse operator or a first-person intent
  // predicate with an exact nominal complement.
  let graph=control_language_structure::analyze(model,&s.text,memory/2,c)?;let nodes=graph["tokens"].as_array().map(Vec::as_slice).unwrap_or(&[]);
  if let Some(n)=nodes.iter().find(|n|span(n).is_some_and(|(a,_)|s.text.get(..a).is_some_and(|p|p.trim().is_empty()))&&matches!(n["relation"].as_str(),Some("discourse"|"advmod"|"parataxis"))&&matches!(n["partOfSpeech"].as_str(),Some("ADV"|"INTJ"|"PART"))){
   let word=n["surface"].as_str().unwrap_or("").to_lowercase();let lex=lexical_operator(language,&word,"repair",memory,c)?;if !lex.is_empty(){if let Some((a,b))=span(n){scopes.push((b,s.text.len(),json!({"actualSourceGrammaticalRepairOperator":n,"originalMarkerSpan":[a,b],"actualSourceLexicalSenses":lex,"actualOriginalRevisionIntent":true}),"repair"));}}
  }
  if let Some(root)=nodes.iter().find(|n|n["head"]==0&&n["partOfSpeech"]=="VERB"){
   let Some(rid)=root["id"].as_u64()else{return Ok(None);};
   if nodes.iter().any(|n|n["head"]==rid&&n["relation"]=="nsubj"&&owner_subject(n,language,pack)){
    let raw=root["surface"].as_str().unwrap_or("").to_lowercase();let mut forms=BTreeSet::from([raw.clone()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(&raw));}let mut evidence=vec![];for form in forms{evidence.extend(lexical_operator(language,&form,"intent",memory,c)?);}
    if !evidence.is_empty(){let objects=nodes.iter().filter(|n|n["head"]==rid&&n["relation"]=="obj"&&matches!(n["partOfSpeech"].as_str(),Some("NOUN"|"PROPN"|"ADJ"|"NUM"))).collect::<Vec<_>>();
     if let [object]=objects.as_slice(){let mut allowed=BTreeSet::from([object["id"].as_u64().unwrap_or(0)]);loop{let old=allowed.clone();for n in nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|id|old.contains(&id))){allowed.insert(n["id"].as_u64().unwrap_or(0));}if old==allowed{break;}}
      let owned=nodes.iter().filter(|n|allowed.contains(&n["id"].as_u64().unwrap_or(0))&&n["partOfSpeech"]!="PUNCT").filter_map(span).collect::<Vec<_>>();
      let outside_ok=nodes.iter().all(|n|allowed.contains(&n["id"].as_u64().unwrap_or(0))||n["id"]==rid||n["head"]==rid&&n["relation"]=="nsubj"&&owner_subject(n,language,pack)||n["partOfSpeech"]=="PUNCT");
      if outside_ok{if let (Some(a),Some(b))=(owned.iter().map(|v|v.0).min(),owned.iter().map(|v|v.1).max()){scopes.push((a,b,json!({"actualFirstPersonInquiryIntentPredicate":root,"actualOriginalIndependentSourceStructure":graph,"actualSourceLexicalSenses":evidence,"actualOriginalRevisionIntent":true,"actualExplicitInquiryIntentRepair":true}),"intent"));}}
     }
    }
   }
  }
 }
 let mut readings=BTreeMap::new();
 for(start,end,marker,force)in scopes{let Some(raw)=s.text.get(start..end)else{continue;};let trimmed=raw.trim();if trimmed.is_empty(){continue;}let offset=start+raw.find(trimmed).unwrap_or(0);let graph=control_language_structure::analyze(model,trimmed,memory/2,c)?;
  let Some(mut fragment)=nominal_shape(trimmed,&graph)else{continue;};let Some(a)=fragment["actualOriginalLocalFragmentSpan"][0].as_u64()else{continue;};let Some(b)=fragment["actualOriginalLocalFragmentSpan"][1].as_u64()else{continue;};fragment["actualOriginalFragmentSpan"]=json!([offset as u64+a,offset as u64+b]);
  let root=&fragment["actualOriginalFragmentRoot"];let form=root["surface"].as_str().unwrap_or("").to_lowercase();let mut forms=BTreeSet::from([form.clone()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(&form));}
  fragment["actualOriginalSourceLemmaAlternatives"]=json!(forms);fragment["actualOriginalMarkerEvidence"]=marker;fragment["actualSourceRepairForce"]=json!(force);fragment["actualSourceLanguage"]=json!(language);fragment["actualOriginalStructureRevision"]=json!(model.revision);fragment["actualOriginalOwnerSource"]=json!(s.source);
  readings.entry(json!([fragment["actualOriginalFragmentSpan"],force,forms]).to_string()).or_insert(fragment);
 }
 if readings.len()==1{Ok(readings.into_values().next())}else{Ok(None)}
}
fn candidates_for_term(s:&Interaction,fragment:&Value,prior:&Value,atom:&Atom,slot:usize,grant:&Value,c:&AtomicBool)->Result<BTreeMap<String,Value>,String>{
 let raw=fragment["actualOriginalFragmentText"].as_str().ok_or("E_STATE: source repair fragment text")?;let language=fragment["actualSourceLanguage"].as_str().unwrap_or("en");let original_language=prior["originalLanguage"].as_str().unwrap_or("en");let pos=fragment["actualOriginalFragmentRoot"]["partOfSpeech"].as_str().unwrap_or("");
 let mut out=BTreeMap::new();
 if atom.predicate=="be"&&slot==1{
  let kind=if pos=="ADJ"{"property"}else if matches!(pos,"NOUN"|"PROPN"){"class"}else{return Ok(out);};
  for lemma in fragment["actualOriginalSourceLemmaAlternatives"].as_array().into_iter().flatten().filter_map(Value::as_str){
   let label=if language=="en"{if kind=="class"{format!("a {lemma}")}else{lemma.into()}}else{format!("{language}:{kind}:{lemma}")};
   out.insert(label.clone(),json!({"actualOriginalFragmentConceptLabel":label,"sourceSemanticType":kind,"actualSourceNominalGrammar":fragment}));
  }return Ok(out);
 }
 if !matches!(pos,"NOUN"|"PROPN"|"NUM"){return Ok(out);}
 let literal=match open_frame_term(s,raw,slot,true){Ok(v)if v.is_string()||v.is_number()=>v,Err(gap)=>{
  for value in gap["options"].as_array().into_iter().flatten().filter_map(Value::as_str){out.insert(value.into(),json!({"actualSourceCompetingNominalIdentity":value,"actualOriginalNominalRoleGap":gap,"requiresOwnerConfirmation":true}));}return Ok(out);
 },_=>return Ok(out)};
 if language!=original_language&&matches!(language,"en"|"fr"|"de"|"ja")&&matches!(original_language,"en"|"fr"|"de"|"ja"){
  let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);
  let known=s.knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(s.time)&&f.atom.predicate==atom.predicate&&f.atom.arguments.len()==atom.arguments.len()).filter_map(|f|f.atom.arguments[slot].as_str()).collect::<BTreeSet<_>>();
  let mut work=grant["work"].as_u64().unwrap_or(0);for value in known{if work==0{return Err("E_RESOURCE: current correction reference candidates remain".into());}work-=1;
   let witness=super::nominal_equivalence_between(language,original_language,raw,value,&mut inter,&mut english,c)?;
   if let Some(row)=witness.filter(|r|r["fullLexicalComponentCoverage"]==true&&r["uniqueComponentRoleAlignment"]==true){out.insert(value.into(),json!({"actualPriorNativeRoleEntity":value,"actualSourceLexicalAlignment":row,"requiresOwnerConfirmation":true,"actualNotAnswerSelected":true}));}
  }
 }
 out.entry(literal.as_str().unwrap_or(raw).to_owned()).or_insert(json!({"actualOriginalLiteralReference":literal,"actualSourceNominalGrammar":fragment,"actualNotAnswerSelected":true}));
 Ok(out)
}
fn revised_query(prior:&Value,changes:&[(usize,usize)],value:&str)->Result<Value,String>{
 let query=prior["query"].clone();let mut atoms=decode::<Vec<Atom>>(&query["atoms"],"prior exact inquiry source role")?;
 for &(i,j)in changes{let Some(a)=atoms.get_mut(i)else{return Err("E_STATE: inquiry repair atom index".into());};let Some(arg)=a.arguments.get_mut(j)else{return Err("E_STATE: inquiry repair role index".into());};if !semantic::variables(arg).is_empty(){return Err("E_STATE: inquiry repair would overwrite answer variable".into());}*arg=json!(value);}
 query_delta::construct(&query,atoms,changes)
}
fn plans(s:&Interaction,fragment:&Value,prior:&Value,grant:&Value,c:&AtomicBool)->Result<Vec<Value>,String>{
 let query=&prior["query"];if !matches!(query["act"].as_str(),Some("query"|"count-query"|"alternative-query"))||query["exactNativeQueryScopeVerified"]!=true{return Ok(vec![]);}
 let atoms=decode::<Vec<Atom>>(&query["atoms"],"original independently admitted inquiry")?;let mut groups=BTreeMap::<String,Vec<(usize,usize)>>::new();
 for(i,a)in atoms.iter().enumerate(){for(j,arg)in a.arguments.iter().enumerate(){if arg.is_string()&&semantic::variables(arg).is_empty(){groups.entry(arg.to_string()).or_default().push((i,j));}}}
 let mut out=BTreeMap::new();let mut bytes=0u64;let memory=grant["memoryBytes"].as_u64().unwrap_or(0);
 for group in groups.into_values(){
  let mut scopes=group.iter().map(|v|vec![*v]).collect::<Vec<_>>();if group.len()>1{scopes.push(group);}
  for changes in scopes{let(i,j)=changes[0];for(value,witness)in candidates_for_term(s,fragment,prior,&atoms[i],j,grant,c)?{
   if changes.iter().all(|(i,j)|atoms[*i].arguments[*j].as_str()==Some(value.as_str())){continue;}
   let q=revised_query(prior,&changes,&value)?;
   let row=json!({"kind":"question-intent-repair","actualOriginalQuestionRecord":prior,"actualRevisedNativeQuery":q,"actualChangedArgumentOccurrences":changes,"sourceRoleBindingWitness":witness,"actualAllUnchangedOriginalArgumentRolesPreserved":true,"actualQuestionProjectionPreserved":true,"actualOriginalRepairFragment":fragment,"worldFactsAsserted":false});
   bytes=bytes.saturating_add(serde_json::to_vec(&row).map_err(|e|e.to_string())?.len()as u64*4);if bytes>memory/8{return Err("E_RESOURCE: source inquiry repair alternatives remain".into());}out.entry(q.to_string()).or_insert(row);
  }}
 }
 // A neutral detached repair can supply a corrected answer rather than
 // change the original question. Explicit first-person intent predicates
 // select only inquiry repair; neutral cases with an actual previously
 // bound answer preserve both source interpretations for owner selection.
 if fragment["actualSourceRepairForce"]!="intent"&&query["act"]=="query"&&prior["lastOutcome"]["supportedBindings"].as_array().is_some_and(|v|!v.is_empty()){
  for (i,a) in atoms.iter().enumerate(){let vars=a.arguments.iter().enumerate().filter(|(_,v)|v["var"].is_string()).collect::<Vec<_>>();if let [(slot,var)]=vars.as_slice(){let name=var["var"].as_str().unwrap_or("");
   if atoms.iter().flat_map(|x|x.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>().len()!=1{continue;}
   for(value,witness)in candidates_for_term(s,fragment,prior,a,*slot,grant,c)?{let mut b=Bindings::new();b.insert(name.into(),json!(value));let statement=semantic::substitute_atom(a,&b)?;if statement.validate(true).is_err(){continue;}
    let row=json!({"kind":"answer-source-assertion","actualOriginalQuestionRecord":prior,"actualOriginalAnswerQueryAtom":a,"actualCorrectedSourceAssertion":statement,"originalAnswerRoleOccurrence":[i,*slot],"sourceRoleBindingWitness":witness,"actualPriorVerifiedAnswerBindings":prior["lastOutcome"]["supportedBindings"],"actualOriginalRepairFragment":fragment,"requiresExplicitOwnerSelection":true,"earlierProofsNotRetracted":true});bytes=bytes.saturating_add(serde_json::to_vec(&row).map_err(|e|e.to_string())?.len()as u64*4);if bytes>memory/8{return Err("E_RESOURCE: source corrected answer alternatives remain".into());}out.entry(json!([i,statement]).to_string()).or_insert(row);
   }
  }}
 }
 Ok(out.into_values().collect())
}
fn label(s:&Interaction,row:&Value,grant:&Value,c:&AtomicBool)->Result<String,String>{
 if row["kind"]=="question-context-continuation"{return continuation::label_for_continuation(s,row,grant,c);}
 let q=if row["kind"]=="question-intent-repair"{row["actualRevisedNativeQuery"]["atoms"].as_array().cloned().unwrap_or_default()}else{vec![row["actualCorrectedSourceAssertion"].clone()]};
 let mut parts=vec![];for value in q{let a=decode::<Atom>(&value,"source pragmatic repair choice")?;let text=if a.validate(true).is_ok(){if s.language=="en"{realize_scoped_leaf(s,&value,grant,c)?}else{surface_graph::realize_multilingual(s,&a,grant,c)?.and_then(|r|r["text"].as_str().map(str::to_owned))}}else{None};
  let rendered=text.unwrap_or_else(||format!("{}{}({})",if a.negative{"not "}else{""},a.predicate,a.arguments.iter().map(|v|v.as_str().map(str::to_owned).or_else(||v["var"].as_str().map(|x|format!("?{x}"))).unwrap_or_else(||v.to_string())).collect::<Vec<_>>().join(", ")));parts.push(rendered);
 }
 let prefix=match(s.language.as_str(),row["kind"].as_str()){("fr",Some("question-intent-repair"))=>"Modifier la question : ",("fr",_)=>"Corriger la réponse en indiquant : ",("de",Some("question-intent-repair"))=>"Die Frage ändern: ",("de",_)=>"Die Antwort berichtigen: ",(_,Some("question-intent-repair"))=>"Revise the question: ",_=>"Correct the answer by stating: "};
 Ok(format!("{prefix}{}",parts.join("; ")))
}
fn prior_live(s:&Interaction,row:&Value)->Option<Value>{
 let prior=&row["actualOriginalQuestionRecord"];let record=discourse_purpose::query_identity(s,prior["queryIdentity"].as_str()?)?;
 if record["digest"]!=prior["digest"]||record["originalSource"]!=prior["originalSource"]||record["query"]!=prior["query"]||!record["queryIntentSupersededBy"].is_null(){return None;}Some(record)
}
fn source_witness_roots(s:&Interaction,value:&Value,out:&mut BTreeSet<String>){
 match value{Value::Object(fields)=>for(key,v)in fields{if matches!(key.as_str(),"source"|"ownerSource"|"utteranceSource"|"referenceSources"|"sourceRoots"|"actualSourceRoots"|"supportSources"|"actualOriginalSource"|"actualPriorSource"|"actualOwnerSource"|"actualCanonicalSource"){for source in v.as_array().into_iter().flatten().filter_map(Value::as_str).chain(v.as_str()){if owner_source(s,source)||live_scope(s).is_some()&&s.evidence.roots().any(|r|r==source){out.insert(source.into());}}}if v.is_array()||v.is_object(){source_witness_roots(s,v,out);}},Value::Array(rows)=>for v in rows{source_witness_roots(s,v,out);},_=>{}}
}
fn apply(s:&mut Interaction,record:&Value,row:&Value,confirmed:bool)->Result<bool,String>{
 let Some(prior)=prior_live(s,row)else{reject(s,"source-pragmatic-repair-target-changed",json!({"actualEarlierInquiryPreserved":true,"worldFactsChanged":false}));return Ok(true);};
 if !valid(s,record)||record["projectIdentity"]!=json!(super::super::super::meaning_context::project_identity(s)){return Err("E_INTEGRITY: pragmatic repair source scope".into());}
 let source=record["source"].as_str().ok_or("E_STATE: source pragmatic repair owner utterance")?;let mut roots=prior["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();roots.insert(source.into());roots.insert(s.source.clone());source_witness_roots(s,&row["sourceRoleBindingWitness"],&mut roots);
 let fragment=&row["actualOriginalRepairFragment"];let (a,b)=fragment["actualOriginalFragmentSpan"][0].as_u64().zip(fragment["actualOriginalFragmentSpan"][1].as_u64()).ok_or("E_SCOPE: pragmatic repair source fragment span")?;
 if record["sourceText"].as_str().and_then(|t|t.get(a as usize..b as usize))!=fragment["actualOriginalFragmentText"].as_str(){return Err("E_INTEGRITY: original pragmatic correction fragment changed".into());}
 if matches!(row["kind"].as_str(),Some("question-context-continuation"|"question-intent-repair")){if !query_delta::validate(s,&prior["query"],&row["actualRevisedNativeQuery"],&row["actualChangedArgumentOccurrences"])?{reject(s,"source-pragmatic-reference-dependency-changed",json!({"actualEarlierInquiryPreserved":true,"actualUnchangedOriginalReferenceNeedsRevalidation":true,"worldFactsChanged":false}));return Ok(true);}}else if !super::super::discourse_purpose::original_query_references_live(s,&prior["query"]){reject(s,"source-pragmatic-original-answer-interpretation-changed",json!({"actualEarlierInquiryPreserved":true,"worldFactsChanged":false}));return Ok(true);}
 if fragment["actualExplicitContrastAnchor"].is_object(){let old=&fragment["actualExplicitContrastAnchor"]["actualOriginalOldOperand"];let bounds=old["actualOriginalFragmentSpan"][0].as_u64().zip(old["actualOriginalFragmentSpan"][1].as_u64());if !bounds.is_some_and(|(a,b)|record["sourceText"].as_str().and_then(|text|text.get(a as usize..b as usize))==old["actualOriginalFragmentText"].as_str()){return Err("E_INTEGRITY: original contrast anchor source span changed".into());}}
 if live_scope(s).is_some()&&!matches!(row["kind"].as_str(),Some("question-context-continuation"|"question-intent-repair")){return Err("E_SCOPE: foreground inquiry repair cannot assert an answer".into());}
 let mut meaning=if row["kind"]=="question-context-continuation"{
  let revised=row["actualRevisedNativeQuery"].clone();let mut m=revised.clone();let kind=row["actualContinuationProjectionKind"].as_str().unwrap_or("fixed-original-role-continuation");
  m["questionProjection"]=if kind=="grounded-answer-role-check"{json!({"actualReadOnlyGroundedBindingContinuation":true})}else{revised["originalQuestionProjection"].clone()};
  m["composition"]=json!("asterion.control.source-pragmatic-inquiry-continuation/1");
  m["actualPragmaticQuestionContinuation"]=json!({"actualPriorInquiryIntentRevised":false,"actualOriginalInquiryNotSuperseded":true,"priorQueryIdentity":prior["queryIdentity"],"priorQuestionSource":prior["originalSource"],"priorQuestionDigest":prior["digest"],"priorOriginalNativeQuery":prior["query"],"priorOriginalQuestionText":prior["originalText"],"priorOriginalQuestionSpan":prior.get("actualAbsoluteOriginalSourceSpan").unwrap_or(&prior["originalSourceSpan"]),"priorOriginalMeaningRoots":prior["meaningRoots"],"priorOriginalQuestionSha256":asterion_store::persistence::hash(prior["originalText"].as_str().unwrap_or("").as_bytes()),"priorOriginalQuestionLanguage":prior["originalLanguage"],"actualPriorOriginalQueryRoleWitnesses":prior["actualOriginalQueryRoleWitnesses"],"actualContinuedNativeQuery":revised,"actualContinuationProjectionKind":kind,"actualOriginalOwnerContinuationSource":source,"actualOriginalOwnerContinuationText":record["sourceText"],"actualOriginalOwnerContinuationSha256":record["sourceSha256"],"actualOriginalOwnerContinuationSourceOffset":record["sourceOriginOffset"],"actualOriginalContinuationFragment":fragment,"actualChangedArgumentOccurrences":row["actualChangedArgumentOccurrences"],"actualOriginalAndContinuedRoleBindings":row["actualOriginalAndContinuedRoleBindings"],"actualSharedVariableBindingPreserved":row["actualSharedVariableBindingPreserved"],"actualSourceRoleBindingWitness":row["sourceRoleBindingWitness"],"actualCompetingSourceLanguageReadings":row["actualCompetingSourceLanguageReadings"],"actualOwnerConfirmedInterpretation":confirmed,"sourceRoots":roots,"actualOriginalQuestionProjectionRetained":true,"actualAllUnchangedOriginalArgumentRolesPreserved":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});m
 }else if row["kind"]=="question-intent-repair"{
  let revised=row["actualRevisedNativeQuery"].clone();let mut m=revised.clone();m["questionProjection"]=revised["originalQuestionProjection"].clone();
  m["composition"]=json!(SCHEMA);m["actualPragmaticQuestionRevision"]=json!({"schema":SCHEMA,"actualPriorInquiryIntentRevised":true,"priorQueryIdentity":prior["queryIdentity"],"priorQuestionSource":prior["originalSource"],"priorQuestionDigest":prior["digest"],"priorOriginalNativeQuery":prior["query"],"actualPriorOriginalQueryRoleWitnesses":prior["actualOriginalQueryRoleWitnesses"],"priorOriginalQuestionLanguage":prior["originalLanguage"],"revisedNativeQuery":revised,"actualOriginalOwnerRepairSource":source,"actualOriginalOwnerRepairText":record["sourceText"],"actualOriginalRepairFragment":fragment,"actualChangedArgumentOccurrences":row["actualChangedArgumentOccurrences"],"actualSourceRoleBindingWitness":row["sourceRoleBindingWitness"],"actualOwnerConfirmedInterpretation":confirmed,"sourceRoots":roots,"actualQuestionProjectionPreserved":true,"actualAllUnchangedOriginalArgumentRolesPreserved":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});m
 }else{
  if !confirmed{return Err("E_SCOPE: a repair fragment cannot automatically assert an answer".into());}
  let atom=decode::<Atom>(&row["actualCorrectedSourceAssertion"],"owner-selected corrected answer")?;atom.validate(true)?;
  json!({"act":"assert","atoms":[atom],"composition":SCHEMA,"actualPragmaticAnswerRepair":{"actualPriorQuestionRecord":prior,"actualOriginalOwnerRepairSource":source,"actualOriginalOwnerRepairText":record["sourceText"],"actualOriginalRepairFragment":fragment,"actualOwnerConfirmedAnswerAssertion":true,"actualCorrectedSourceAssertion":atom,"sourceRoots":roots,"earlierProofsNotRetracted":true,"externalEffectsAuthorized":false}})
 };
 query_delta::materialize(&mut meaning);
 if !query_delta::selected_references(s,&mut meaning,&row["sourceRoleBindingWitness"],confirmed)?{reject(s,"source-pragmatic-replacement-reference-changed",json!({"actualEarlierInquiryPreserved":true,"actualSelectedReplacementReferenceNoLongerRevalidated":true,"worldFactsChanged":false}));return Ok(true);}
 meaning["clarifiedBy"]=json!({"kind":if row["kind"]=="question-context-continuation"{"exact-owner-source-pragmatic-continuation"}else{"exact-owner-source-pragmatic-correction"},"source":source,"referenceSources":roots,"ownerSelectionSource":if confirmed{json!(s.source)}else{Value::Null}});
 s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"actualOriginalPriorInquiryScopeRevalidated":true,"originalUtteranceSource":source,"externalEffectsAuthorized":false}]);s.language=fragment["actualSourceLanguage"].as_str().unwrap_or("en").into();s.discourse.as_object_mut().map(|d|d.remove(FIELD));s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;Ok(true)
}
pub(super) fn choose_pending(s:&mut Interaction)->Result<bool,String>{
 let Some(record)=s.discourse.get(FIELD).cloned()else{return Ok(false);};if !valid(s,&record)||record["projectIdentity"]!=json!(super::super::super::meaning_context::project_identity(s)){s.discourse.as_object_mut().map(|d|d.remove(FIELD));return Ok(false);}
 if record["source"]==s.source&&record["sourceOriginOffset"].as_u64()!=Some(s.source_text_origin_offset){return Ok(false);}
 let choices=record["choices"].as_array().ok_or("E_STATE: pragmatic source repair choices")?;
 let labels=choices.iter().map(|v|v["label"].clone()).collect::<Vec<_>>();
 let choice=if live_scope(s).is_some(){let exact=labels.iter().enumerate().filter(|(_,r)|r.as_str()==Some(s.text.trim())).map(|(i,_)|i).collect::<Vec<_>>();if exact.len()==1{exact.first().copied()}else{None}}else{select_option(&s.text,&labels)};
 let Some(i)=choice else{if live_scope(s).is_none(){s.discourse.as_object_mut().map(|d|d.remove(FIELD));}return Ok(false);};
 let Some(row)=choices.get(i)else{return Ok(false);};apply(s,&record,row,true)
}
fn continuation_languages(s:&mut Interaction,purposes:&[Value],grant:&Value)->Result<(Vec<String>,Option<String>),String>{
 let selected=automatic_language::candidates(s,grant)?;let mut languages=selected.languages.clone();if languages.is_empty(){languages.extend(purposes.iter().filter_map(|r|r["originalLanguage"].as_str().map(str::to_owned)));}let current=super::super::super::source_requested_operation::language_for_structure(s,grant)?;if !languages.contains(&current){languages.push(current.clone());}
 languages.sort();languages.dedup();let preferred=if selected.explicit||selected.evidence["relativeSourceEvidenceQualified"]==true&&selected.evidence["sourceEvidenceQualified"]==true{Some(current)}else{None};Ok((languages,preferred))
}
fn start_continuation(s:&mut Interaction,purposes:Vec<Value>,languages:&[String],preferred:Option<String>,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let mut readings=vec![];for language in languages.iter().filter(|v|matches!(v.as_str(),"en"|"fr"|"de"|"ja")){readings.extend(continuation::acquire(s,language,grant,c)?);}continuation_cursor::start(s,readings,purposes,preferred,grant)
}
pub(super) fn begin_continuation(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let purposes=discourse_purpose::repair_purposes(s);if purposes.is_empty()||!owner_source(s,&s.source)||continuation_cursor::dismissed(s){return Ok(false);}let(languages,preferred)=continuation_languages(s,&purposes,grant)?;start_continuation(s,purposes,&languages,preferred,grant,c)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let purposes=discourse_purpose::repair_purposes(s);if !owner_source(s,&s.source)||continuation_cursor::dismissed(s){return Ok(false);}
 if purposes.is_empty()&&!discourse_purpose::anchored_repair_possible(s){return Ok(false);}
 let(languages,preferred)=continuation_languages(s,&purposes,grant)?;let mut anchored=BTreeMap::new();let mut contrast_fragments=vec![];
 for language in languages.iter().filter(|v|matches!(v.as_str(),"en"|"fr"|"de"|"ja")){contrast_fragments.extend(contrast_delta::acquire(s,language,grant,c)?);}
 if !contrast_fragments.is_empty(){let historical=discourse_purpose::anchored_repair_purposes(s);let mut remaining=grant["work"].as_u64().unwrap_or(0);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut bytes=0u64;for fragment in contrast_fragments{for prior in &historical{if remaining==0{return Err("E_RESOURCE: source-qualified retained inquiry contrast candidates remain".into());}remaining-=1;let mut local=grant.clone();local["work"]=json!(remaining);for row in contrast_delta::plans(s,&fragment,prior,&local,c)?{bytes=bytes.saturating_add(crate::cognition::workspace::serialized_extent(&row)?.saturating_mul(4));if bytes>memory/8{return Err("E_RESOURCE: native original contrast candidate memory".into());}anchored.entry(json!([row["kind"],prior["queryIdentity"],row["actualRevisedNativeQuery"],row["actualCorrectedSourceAssertion"],fragment["actualSourceLanguage"]]).to_string()).or_insert(row);}}}}
 if !anchored.is_empty(){return finish_choices(s,anchored.into_values().collect(),false,grant,c);}
 if purposes.is_empty(){return Ok(false);}
 let mut source_readings=vec![];
 for language in languages.iter().filter(|v|matches!(v.as_str(),"en"|"fr"|"de")){if let Some(row)=repair_fragment(s,language,grant,c)?{source_readings.push(row);}}
 if source_readings.is_empty(){return start_continuation(s,purposes,&languages,preferred,grant,c);}
 let mut choices=BTreeMap::<String,Value>::new();for fragment in source_readings{for prior in &purposes{for row in plans(s,&fragment,prior,grant,c)?{let key=json!([row["kind"],prior["queryIdentity"],row["actualRevisedNativeQuery"],row["actualCorrectedSourceAssertion"],fragment["actualSourceLanguage"]]).to_string();choices.entry(key).or_insert(row);}}}
 finish_choices(s,choices.into_values().collect(),false,grant,c)
}
pub(super) fn admitted_continuation_pending(s:&Interaction)->bool{continuation_cursor::admitted_pending(s)}
pub(super) fn advance_continuation(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{if !continuation_cursor::active(s){return Ok(false);}continuation_cursor::advance(s,grant,c)?;Ok(true)}
fn finish_choices(s:&mut Interaction,mut choices:Vec<Value>,is_continuation:bool,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 // Read-only foreground scope cannot silently choose an inquiry just
 // because an alternative could have asserted a fact. Keep the competing
 // interpretation unresolved and ask for an explicit complete choice.
 let unsupported_assertion=live_scope(s).is_some()&&choices.iter().any(|r|!matches!(r["kind"].as_str(),Some("question-intent-repair"|"question-context-continuation")));
 if live_scope(s).is_some(){choices.retain(|r|matches!(r["kind"].as_str(),Some("question-intent-repair"|"question-context-continuation")));}
 if choices.is_empty(){return Ok(false);}
 let source_language=choices[0]["actualOriginalRepairFragment"]["actualSourceLanguage"].as_str().unwrap_or("en").to_owned();
 let record=scoped_seal(s,json!({"schema":SCHEMA,"source":s.source,"sourceText":s.text,"sourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"sourceOriginOffset":s.source_text_origin_offset,"projectIdentity":super::super::super::meaning_context::project_identity(s),"choices":choices,"externalEffectsAuthorized":false}))?;
 if let [row]=choices.as_slice(){if !unsupported_assertion&&matches!(row["kind"].as_str(),Some("question-intent-repair"|"question-context-continuation"))&&row["sourceRoleBindingWitness"]["requiresOwnerConfirmation"]!=true&&!row["actualCompetingSourceLanguageReadings"].as_array().is_some_and(|rows|rows.iter().any(|r|r["actualSourceRoleBindingWitness"]["requiresOwnerConfirmation"]==true)){return apply(s,&record,row,false);}}
 let previous=std::mem::replace(&mut s.language,source_language.clone());let mut label_grant=grant.clone();if is_continuation{label_grant["work"]=json!(grant["work"].as_u64().unwrap_or(0)/(choices.len().max(1)as u64));}let prepared=(||->Result<(),String>{for row in &mut choices{row["label"]=json!(label(s,row,&label_grant,c)?);}Ok(())})();s.language=previous;prepared?;
 let pending=scoped_seal(s,json!({"schema":SCHEMA,"source":s.source,"sourceText":s.text,"sourceSha256":asterion_store::persistence::hash(s.text.as_bytes()),"sourceOriginOffset":s.source_text_origin_offset,"projectIdentity":super::super::super::meaning_context::project_identity(s),"choices":choices,"externalEffectsAuthorized":false}))?;
 let labels=choices.iter().map(|r|r["label"].as_str().unwrap_or("").to_owned()).collect::<Vec<_>>();
 let intro=if is_continuation{match source_language.as_str(){"fr"=>"Comment souhaitez-vous poursuivre la question précédente ?","de"=>"Wie möchtest du die frühere Frage fortsetzen?","ja"=>"先ほどの質問をどのように続けますか？",_=>"How did you mean to continue the earlier question?"}}else{match source_language.as_str(){"fr"=>"Quelle interprétation vouliez-vous corriger ?","de"=>"Welche Lesart sollte ich korrigieren?",_=>"Which part did you mean to correct?"}};
 let mut text=format!("{intro}\n{}",labels.iter().enumerate().map(|(i,l)|format!("{}. {l}",i+1)).collect::<Vec<_>>().join("\n"));
 if live_scope(s).is_some(){text.push_str(match source_language.as_str(){"fr"=>"\nPour choisir, indiquez la formulation complète.","de"=>"\nNenne die vollständige gewünschte Formulierung.","ja"=>"\n選びたい質問を全文で示してください。",_=>"\nTo choose, state the complete wording."});}
 if unsupported_assertion{text.push_str(match source_language.as_str(){"fr"=>"\nSi vous corrigiez plutôt un fait, formulez-le entièrement.","de"=>"\nWenn du stattdessen eine Tatsache korrigieren wolltest, formuliere sie vollständig.","ja"=>"\n事実の訂正なら、その内容を完全な文で示してください。",_=>"\nIf you meant to correct a fact instead, state it in full."});}
 s.responses.push(json!({"text":text,"basis":if is_continuation{"native-source-pragmatic-continuation-clarification"}else{"native-source-pragmatic-repair-clarification"}}));s.language=source_language;
 if is_continuation{s.meaning=json!({"act":"source-conversation-clarification","originalUtteranceSource":s.source,"actualPragmaticContinuationPending":true,"originalReadingAmbiguous":true,"externalEffectsAuthorized":false});}
 s.discourse[FIELD]=pending;reject(s,if is_continuation{"source-pragmatic-inquiry-continuation-choice"}else{"source-pragmatic-inquiry-repair-choice"},json!({"options":labels,"earlierInquiryAndWorldFactsPreserved":true}));Ok(true)
}
/// An explicit full owner statement correcting an actual inferred answer
/// can contribute new source evidence even when no owner base fact is the
/// prior answer. Never delete the assistant's prior proof or an unrelated
/// source premise to make the new assertion appear true.
pub(super) fn full_answer_repair(s:&mut Interaction,record:&Value,originals:&[Atom],c:&AtomicBool)->Result<bool,String>{
 if live_scope(s).is_some(){return Ok(false);}
 let purposes=discourse_purpose::repair_purposes(s);let mut matches=vec![];
 for p in purposes{
  let q=decode::<Vec<Atom>>(&p["query"]["atoms"],"prior inquiry answer correction")?;
  for row in p["lastOutcome"]["supportedBindings"].as_array().into_iter().flatten(){let Ok(bind)=decode::<Bindings>(row,"actual previously supported answer binding")else{continue;};
   for atom in &q{if c.load(Ordering::Acquire){return Err("E_CANCELLED: source answer correction proof".into());}let ground=semantic::substitute_atom(atom,&bind)?;if ground.validate(true).is_err(){continue;}if originals.iter().any(|a|*a==ground.opposite()){matches.push(json!({"actualPriorQuestion":p,"actualPriorSupportedAnswerAtom":ground,"actualPriorSupportBindings":row}));}}
  }
 }
 if matches.is_empty(){return Ok(false);}
 let mut roots=BTreeSet::from([s.source.clone()]);for r in &matches{roots.extend(r["actualPriorQuestion"]["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}
 let mut meaning=record["foreignMeaning"].clone();meaning["actualPragmaticAnswerRepair"]=json!({"actualPriorSupportedAnswerWitnesses":matches,"actualCurrentOriginalRepairSource":s.source,"actualCurrentOriginalRepairText":s.text,"actualExplicitCurrentOwnerAssertion":true,"actualOriginalCorrectionMarker":record["markerEvidence"],"sourceRoots":roots,"earlierProofsNotRetracted":true,"externalEffectsAuthorized":false});
 meaning["clarifiedBy"]=json!({"source":s.source,"referenceSources":roots,"kind":"current-explicit-owner-answer-repair"});s.meaning=meaning;s.interpretations=json!([{"meaning":s.meaning,"actualPriorAnsweredInquiryRevalidated":true,"externalEffectsAuthorized":false}]);s.phase="interpret".into();s.pending=None;s.blocker=Value::Null;s.language=record["language"].as_str().unwrap_or("en").into();Ok(true)
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{let row=&s.discourse[FIELD];let mut out=continuation_cursor::roots(s);if valid(s,row){out.extend(row["source"].as_str().map(str::to_owned));for choice in row["choices"].as_array().into_iter().flatten(){out.extend(choice["actualOriginalQuestionRecord"]["meaningRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}}out}
