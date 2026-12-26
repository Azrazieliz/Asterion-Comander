//! Shared semantic role representation for source-trained multilingual
//! structural packs. Lexical predicates are namespaced by learned language;
//! cross-language equivalence is acquired by the same validated role mapping
//! as monolingual wording, not a hardcoded translation dictionary.
use super::*;
const SCHEMA:&str="asterion.control.native-multilingual-role-frame/1";
fn phrase(nodes:&[Value],root:u64,text:&str,excluded:&BTreeSet<u64>)->Option<(String,Value,BTreeSet<u64>)>{
 fn visit(nodes:&[Value],id:u64,excluded:&BTreeSet<u64>,seen:&mut BTreeSet<u64>)->Option<()>{
  if !seen.insert(id){return None;}for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(id)){
   let child=n["id"].as_u64()?;if excluded.contains(&child){continue;}
   if !matches!(n["relation"].as_str()?.split(':').next()?,"det"|"amod"|"compound"|"flat"|"fixed"|"nummod"|"punct"){return None;}visit(nodes,child,excluded,seen)?;
  }Some(())
 }
 let mut seen=BTreeSet::new();visit(nodes,root,excluded,&mut seen)?;
 let selected=nodes.iter().filter(|n|n["id"].as_u64().is_some_and(|id|seen.contains(&id))&&n["partOfSpeech"]!="PUNCT").collect::<Vec<_>>();
 let first=selected.first()?;let last=selected.last()?;let a=first["byteSpan"][0].as_u64()?as usize;let mut b=last["byteSpan"][1].as_u64()?as usize;
 if text.get(b..)?.trim().is_empty(){let raw=text.get(a..b)?;b=a+raw.trim_end_matches(['.','?','!']).len();}
 if a>=b{return None;}Some((text.get(a..b)?.into(),json!([a,b]),seen))
}
fn term(s:&Interaction,nodes:&[Value],id:u64,text:&str,excluded:&BTreeSet<u64>,ask:bool,slot:usize,inventory:&Value)->Option<(Value,Value,BTreeSet<u64>)>{
 let node=nodes.iter().find(|r|r["id"].as_u64()==Some(id))?;let (raw,span,ids)=phrase(nodes,id,text,excluded)?;
 let tag=node["tag"].as_str().unwrap_or("");let word=raw.to_lowercase();
 let interrogative=ask&&raw.split_whitespace().count()==1&&matches!(node["partOfSpeech"].as_str(),Some("PRON"|"DET"|"ADV"))&&
  (tag.contains("PronType=Int")||tag.contains("PronType=Rel")||inventory["interrogativeForms"].get(&word).is_some());
 let value=if interrogative{json!({"var":"answer"})}else{open_frame_term(s,&raw,slot,ask).ok()?};
 Some((value,span,ids))
}
fn derive(s:&Interaction,text:&str,language:&str,pack:&control_language_structure::multilingual_pack::Pack,graph:&Value,rank:usize)->Vec<Value>{
 let Some(nodes)=graph["tokens"].as_array()else{return vec![];};let Some(root)=nodes.iter().find(|n|n["head"]==0&&n["partOfSpeech"]=="VERB")else{return vec![];};
 let Some(rid)=root["id"].as_u64()else{return vec![];};let ask=text.trim_end().ends_with('?');
 let tag=root["tag"].as_str().unwrap_or("");if tag.contains("Mood=Imp")||tag.contains("VerbForm=Ger")||tag.contains("VerbForm=Part"){return vec![];}
 let mut covered=BTreeSet::from([rid]);let mut left=None;let mut right=None;let mut oblique=None;let mut neg_markers=vec![];
 for n in nodes.iter().filter(|n|n["head"].as_u64()==Some(rid)){
  let Some(id)=n["id"].as_u64()else{return vec![];};let word=n["surface"].as_str().unwrap_or("").to_lowercase();
  match n["relation"].as_str().unwrap_or(""){
   "nsubj" if left.is_none()=>left=Some(id),"obj" if right.is_none()=>right=Some(id),"obl"|"obl:arg" if oblique.is_none()=>oblique=Some(id),
   "advmod"|"neg" if n["tag"].as_str().is_some_and(|v|v.contains("Polarity=Neg"))||pack.surface["negativeForms"].get(&word).is_some()=>{neg_markers.push(word);covered.insert(id);},
   "punct"=>{covered.insert(id);},_=>return vec![],
  }
 }
 // The ordinary French negative construction has a pas marker, optionally
 // the corpus-attested preverbal ne/n'. Do not flatten negative restriction
 // ne ... que or an unknown negative construction into Boolean denial.
 let negative=if neg_markers.is_empty(){false}else if language=="fr"&&neg_markers.iter().any(|w|w=="pas")&&neg_markers.iter().all(|w|matches!(w.as_str(),"pas"|"ne"|"n'")){true}else{return vec![];};
 let Some(l)=left else{return vec![];};let mut excluded=BTreeSet::new();let (r,case)=match(right,oblique){
  (Some(r),None)=>(r,None),
  (None,Some(r))=>{
   let rows=nodes.iter().filter(|n|n["head"].as_u64()==Some(r)&&n["relation"]=="case"&&n["partOfSpeech"]=="ADP").collect::<Vec<_>>();
   let [case]=rows.as_slice()else{return vec![];};let Some(id)=case["id"].as_u64()else{return vec![];};excluded.insert(id);covered.insert(id);
   let word=case["surface"].as_str().unwrap_or("").to_lowercase();if pack.surface["caseForms"].get(&word).is_none(){return vec![];}(r,Some(word))
  },_=>return vec![],
 };
 let (Some((a,ap,aa)),Some((b,bp,bb)))=(term(s,nodes,l,text,&excluded,ask,0,&pack.surface),term(s,nodes,r,text,&excluded,ask,1,&pack.surface))else{return vec![];};
 covered.extend(aa);covered.extend(bb);
 if nodes.iter().any(|n|n["id"].as_u64().is_none_or(|id|!covered.contains(&id)))||a.is_object()&&b.is_object(){return vec![];}
 let surface=root["surface"].as_str().unwrap_or("").to_lowercase();let mut out=vec![];
 for lemma in pack.finite_source_lemmas.get(&surface).into_iter().flatten().cloned(){
  let profiles=pack.surface["finiteVerbForms"][&lemma].as_array().into_iter().flatten().filter(|v|v["surface"]==surface&&v["tense"]=="Pres"&&v["mood"]=="Ind").cloned().collect::<Vec<_>>();
  if profiles.is_empty(){continue;}
  let count=profiles.iter().map(|r|r["observations"].as_u64().unwrap_or(0)).sum::<u64>();
  let pred=if let Some(case)=&case{format!("{language}:preposition:{lemma}:{case}")}else{format!("{language}:{lemma}")};
  let atom=Atom{predicate:pred,arguments:vec![a.clone(),b.clone()],negative};if atom.validate(!ask).is_err(){continue;}
  let evidence=json!({"language":language,"nativeModelRevision":pack.model.revision,"sourceFitSha256":pack.surface["fitSha256"],"surfaceInventoryRevision":pack.surface["revision"],"sourceObservedForm":surface,"sourceLemma":lemma,"formProfiles":profiles,"sourceAttestedCount":count,"sourceRoleOrder":pack.surface["dominantRoleOrder"],"sourcePredicateSpan":root["byteSpan"],"case":case,"negativeMarkers":neg_markers,"sourceSubjectSpan":ap,"sourceObjectSpan":bp,"sourceTokensCovered":covered,"structureRank":rank,"completeSourceCoverage":true,"generalLanguageQualified":false,"externalModel":false});
  out.push(json!({"meaning":{"act":if ask{"query"}else{"assert"},"atoms":[atom],"composition":SCHEMA,"foreignRoleShape":evidence},"sourceEvidence":evidence}));
 }
 out
}
/// A second independently acquired construction resolves a raw interrogative
/// whose case/role is uniquely attested but whose dependency lattice mislabels
/// the remaining nominal. It is query-only, with exact finite lexical and
/// root transitivity evidence; no ambiguous source fact is asserted.
fn interrogative_role_projection(s:&Interaction,text:&str,language:&str,pack:&control_language_structure::multilingual_pack::Pack,graphs:&[&Value])->Vec<Value>{
 if !text.trim_end().ends_with('?'){return vec![];}let mut out=vec![];
 for (rank,graph) in graphs.iter().enumerate(){let Some(nodes)=graph["tokens"].as_array()else{continue;};let semantic=nodes.iter().filter(|n|n["partOfSpeech"]!="PUNCT").collect::<Vec<_>>();let [first,verb,last]=semantic.as_slice()else{continue;};
  if verb["head"]!=0||verb["partOfSpeech"]!="VERB"||!matches!(first["partOfSpeech"].as_str(),Some("PRON"|"DET"|"ADV"|"NOUN"|"PROPN"))||!matches!(last["partOfSpeech"].as_str(),Some("PRON"|"DET"|"ADV"|"NOUN"|"PROPN")){continue;}
  let first_form=first["surface"].as_str().unwrap_or("").to_lowercase();let last_form=last["surface"].as_str().unwrap_or("").to_lowercase();
  let profile=|form:&str|pack.surface["interrogativeRoleProfiles"][form].as_array().cloned().unwrap_or_default();let left=profile(&first_form);let right=profile(&last_form);
  let (wh,other,profiles,wh_first)=match(left.is_empty(),right.is_empty()){(false,true)=>(*first,*last,left,true),(true,false)=>(*last,*first,right,false),_=>continue};
  let roles=profiles.iter().filter_map(|r|r["role"].as_str()).collect::<BTreeSet<_>>();if roles.len()!=1{continue;}let role=*roles.first().unwrap_or(&"");if !matches!(role,"nsubj"|"obj"){continue;}
  if profiles.iter().map(|r|r["observations"].as_u64().unwrap_or(0)).sum::<u64>()<2||profiles.iter().any(|r|r["case"]=="_"){continue;}
  // The actual original trained order also corroborates the proposed roles;
  // do not infer a subject/object reversal from word order alone.
  let dominant=pack.surface["dominantRoleOrder"]["roles"].as_array().map(|v|v.iter().filter_map(Value::as_str).collect::<Vec<_>>()).unwrap_or_default();
  let source_order=if wh_first&&role=="nsubj"||!wh_first&&role=="obj"{vec!["subject","predicate","object"]}else{vec!["object","predicate","subject"]};if source_order!=dominant{continue;}
  let Some(oid)=other["id"].as_u64()else{continue;};let excluded=BTreeSet::new();let Some((term,span,_))=term(s,nodes,oid,text,&excluded,false,if role=="nsubj"{1}else{0},&pack.surface)else{continue;};if !term.is_string(){continue;}
  let surface=verb["surface"].as_str().unwrap_or("").to_lowercase();
  for lemma in pack.finite_source_lemmas.get(&surface).into_iter().flatten().cloned(){let transitive=pack.surface["rootTransitivePredicates"][&lemma].as_u64().unwrap_or(0);if transitive==0{continue;}
   let finite=pack.surface["finiteVerbForms"][&lemma].as_array().into_iter().flatten().filter(|r|r["surface"]==surface&&r["tense"]=="Pres"&&r["mood"]=="Ind").cloned().collect::<Vec<_>>();if finite.is_empty(){continue;}
   let variable=json!({"var":"answer"});let (a,b,ap,bp)=if role=="nsubj"{(variable,term.clone(),wh["byteSpan"].clone(),span.clone())}else{(term.clone(),variable,span.clone(),wh["byteSpan"].clone())};let atom=Atom{predicate:format!("{language}:{lemma}"),arguments:vec![a,b],negative:false};if atom.validate(false).is_err(){continue;}
   // Downstream source-conditioned lexical transfer requires the same finite-form
   // witness as the direct dependency path. This is measured in the independent
   // source inventory, not inferred from the current target fact.
   let finite_count=finite.iter().filter_map(|row|row["observations"].as_u64()).sum::<u64>();if finite_count==0{continue;}
   let evidence=json!({"language":language,"nativeModelRevision":pack.model.revision,"sourceFitSha256":pack.surface["fitSha256"],"surfaceInventoryRevision":pack.surface["revision"],"sourceObservedForm":surface,"sourceLemma":lemma,"sourceAttestedCount":finite_count,"sourceTransitiveRootObservations":transitive,"sourceInterrogativeRoleCaseProfiles":profiles,"formProfiles":finite,"sourceRoleOrder":pack.surface["dominantRoleOrder"],"sourcePredicateSpan":verb["byteSpan"],"sourceSubjectSpan":ap,"sourceObjectSpan":bp,"structureRank":rank,"sourceCaseRoleProjection":true,"completeSourceCoverage":true,"queryOnly":true,"generalLanguageQualified":false,"externalModel":false});out.push(json!({"meaning":{"act":"query","atoms":[atom],"composition":SCHEMA,"foreignRoleShape":evidence},"sourceEvidence":evidence}));
  }
 }
 out
}
pub(super) fn read(s:&Interaction,text:&str,language:&str,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let newly_loaded=!control_language_structure::multilingual_pack::loaded(language);let pack=match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(p))=>p,Ok(None)=>return Ok(None),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)};
 let available=if newly_loaded{memory.saturating_sub(pack.manifest["residentBytes"].as_u64().unwrap_or(0))}else{memory};
 let graph=control_language_structure::analyze(&pack.model,text,available,cancel)?;
 let lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,text,6,8,available/4,cancel)?;
 let mut rows=derive(s,text,language,pack,&graph,0);
 for (i,p) in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){rows.extend(derive(s,text,language,pack,&p["graph"],i+1));}
 if rows.is_empty(){let graphs=std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).collect::<Vec<_>>();rows=interrogative_role_projection(s,text,language,pack,&graphs);}
 // An explicitly delimited clause (e.g. a teaching pair's source span) may
 // omit terminal punctuation. The original structural corpora mostly mark
 // sentence boundaries, so an otherwise unparsed clause can be reconsidered
 // with a synthetic terminal context marker. Its token must be punctuation
 // only; every semantic role must remain wholly inside original bytes.
 if rows.is_empty()&&!text.trim_end().ends_with(['.','?','!','。','？','！'])&&text.len()<2048{
  let original_len=text.len();let contextual=format!("{text}.");let boundary_graph=control_language_structure::analyze(&pack.model,&contextual,available,cancel)?;let boundary_lattice=control_language_structure::joint_structure::analyze_hypotheses(&pack.model,&contextual,6,8,available/4,cancel)?;
  for(rank,g)in std::iter::once(&boundary_graph).chain(boundary_lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){
   let Some(tokens)=g["tokens"].as_array()else{continue;};let synthetic=tokens.iter().filter(|n|n["byteSpan"][1].as_u64().unwrap_or(u64::MAX)>original_len as u64).collect::<Vec<_>>();let [marker]=synthetic.as_slice()else{continue;};
   if marker["surface"]!="."||marker["partOfSpeech"]!="PUNCT"||marker["relation"]!="punct"||marker["byteSpan"]!=json!([original_len,original_len+1]){continue;}
   for mut row in derive(s,text,language,pack,g,rank){let mut source=row["sourceEvidence"].clone();if ["sourceSubjectSpan","sourceObjectSpan","sourcePredicateSpan"].iter().any(|key|source[*key][1].as_u64().is_none_or(|b|b>original_len as u64)){continue;}
    if let Some(covered)=source["sourceTokensCovered"].as_array_mut(){covered.retain(|v|v!=&marker["id"]);}
    source["terminalBoundaryContext"]=json!({"syntheticPunctuationOnly":true,"originalSourceByteCount":original_len,"syntheticBoundarySpan":[original_len,original_len+1],"semanticRoleContentFromOriginal":true,"originalTextModified":false});row["sourceEvidence"]=source.clone();row["meaning"]["foreignRoleShape"]=source;rows.push(row);
   }
  }
 }
 // An independently recovered interrogative role is not a literal
 // previously unknown proper name just because another lattice hypothesis
 // mislabels the same surface span. Preserve an actual known namesake as
 // ambiguity, but reject ungrounded literal WH alternatives.
 let mut interrogative_spans=BTreeSet::new();
 for row in &rows{for (slot,key) in ["sourceSubjectSpan","sourceObjectSpan"].iter().enumerate(){if row["meaning"]["atoms"][0]["arguments"][slot]["var"]=="answer"{interrogative_spans.insert(row["sourceEvidence"][*key].to_string());}}}
 rows.retain(|row|["sourceSubjectSpan","sourceObjectSpan"].iter().enumerate().all(|(slot,key)|{
  let arg=&row["meaning"]["atoms"][0]["arguments"][slot];
  if !interrogative_spans.contains(&row["sourceEvidence"][*key].to_string())||arg.is_object(){return true;}
  arg.as_str().is_some_and(|name|s.knowledge.bases.iter().any(|f|f.atom.arguments.iter().any(|v|v.as_str()==Some(name))&&f.valid.contains(s.time)))
 }));
 let mut seen=BTreeSet::new();rows.retain(|r|seen.insert(r["meaning"]["atoms"].to_string()));
 if rows.len()==1{Ok(rows.pop())}else{Ok(None)}
}
/// Independent sentence boundaries carry no inferred coordination operator.
/// Each clause is acquired with the same original native structural model.
/// Questions keep separate answer-variable scopes; assertions retain their
/// own atoms and exact byte spans within a shared attributed utterance.
fn independent_source_spans(text:&str)->Option<Vec<(usize,usize)>>{
 let mut spans=vec![];let mut start=0usize;
 for(i,c)in text.char_indices(){
  if !matches!(c,'.'|'?'|'!'){continue;}
  let end=i+c.len_utf8();
  if text.get(end..)?.chars().next().is_some_and(|v|!v.is_whitespace()){continue;}
  let raw=text.get(start..end)?;let trimmed=raw.trim_start();let a=end-trimmed.len();
  if trimmed.is_empty(){return None;}
  spans.push((a,end));start=end;if spans.len()>8{return None;}
 }
 if !text.get(start..)?.trim().is_empty()||spans.len()<2{return None;}Some(spans)
}
fn compound_first(s:&mut Interaction,selection:&automatic_language::Selection,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let Some(spans)=independent_source_spans(&s.text)else{return Ok(false);};
 let mut candidates=vec![];
 for language in selection.languages.iter().filter(|v|matches!(v.as_str(),"fr"|"de")){
  let mut clauses=vec![];let mut acts=BTreeSet::new();
  for &(start,end) in &spans{
   let raw=s.text.get(start..end).unwrap_or_default();
   let Some(row)=read(s,raw,language,grant,cancel)?else{break;};
   let lemma=row["sourceEvidence"]["sourceLemma"].as_str().unwrap_or_default();
   let Some(witness)=automatic_language::lexical_witness(selection,language,lemma,"VERB",grant,cancel)?else{break;};
   let mut meaning=row["meaning"].clone();meaning["sourceLanguageIdentification"]=witness;
   acts.insert(meaning["act"].as_str().unwrap_or_default().to_owned());
   clauses.push(json!({"startByte":start,"endByte":end,"text":raw,"state":"understood","verifiedSingleMeaning":true,"interpretations":[{"meaning":meaning,"originalForeignStructure":row,"originalUtteranceSource":s.source}]}));
  }
  if clauses.len()==spans.len()&&acts.len()==1{candidates.push((language.clone(),clauses,acts.into_iter().next().unwrap_or_default()));}
 }
 if candidates.len()!=1||automatic_language::english_source_conflict(s,selection,grant,cancel)?{return Ok(false);}
 let(language,clauses,act)=candidates.pop().unwrap();
 let boundaries=spans.windows(2).map(|p|json!({"startByte":p[0].1,"endByte":p[1].0,"text":s.text.get(p[0].1..p[1].0).unwrap_or_default()})).collect::<Vec<_>>();
 let receipt=json!({"schema":"asterion.control.compound-language/1","originalSurfacePreserved":true,"complete":true,"fullyUnderstood":true,"clauses":clauses,"boundaries":boundaries,"originalSourceLanguage":language,"independentClauseScopes":true,"crossClauseVariableBindingAssumed":false});
 s.language=language;
 if act=="query"{
  super::super::compound::begin(s,&json!({"compoundInterpretation":receipt}))?;
 }else if act=="assert"{
  let mut atoms=vec![];
  for clause in receipt["clauses"].as_array().into_iter().flatten(){
   let rows=decode::<Vec<Atom>>(&clause["interpretations"][0]["meaning"]["atoms"],"multilingual compound source assertion")?;
   if rows.iter().any(|a|a.validate(true).is_err()){return Ok(false);}atoms.extend(rows);
  }
  s.meaning=json!({"act":"assert","atoms":atoms,"composition":SCHEMA,"foreignCompoundStructure":receipt,"completeSourceCoverage":true});
  s.interpretations=Value::Array(receipt["clauses"].as_array().into_iter().flatten().flat_map(|r|r["interpretations"].as_array().into_iter().flatten().cloned()).collect());
  s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;
 }else{return Ok(false);}
 experience(s,"language.native-multilingual-composition",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}let selection=automatic_language::candidates(s,grant)?;if compound_first(s,&selection,grant,cancel)?{return Ok(true);}let mut candidates=vec![];for selected in selection.languages.iter().filter(|v|matches!(v.as_str(),"fr"|"de")){let Some(row)=read(s,&s.text,selected,grant,cancel)?else{continue;};let lemma=row["sourceEvidence"]["sourceLemma"].as_str().unwrap_or("");let Some(witness)=automatic_language::lexical_witness(&selection,selected,lemma,"VERB",grant,cancel)?else{continue;};candidates.push((selected.clone(),row,witness));}if candidates.len()!=1||automatic_language::english_source_conflict(s,&selection,grant,cancel)?{return Ok(false);}let (selected,row,witness)=candidates.pop().unwrap();
 s.meaning=row["meaning"].clone();s.meaning["sourceLanguageIdentification"]=witness;s.interpretations=json!([{"meaning":s.meaning,"originalForeignStructure":row,"originalUtteranceSource":s.source,"externalEffectsAuthorized":false}]);
 s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language=selected;experience(s,"language.native-multilingual-role-composition",1,Some(true),Value::Null);Ok(true)
}
pub(super) fn lexical_context(atom:&Atom,text:&str,memory:u64,cancel:&AtomicBool)->Result<Value,String>{
 let Some((language,rest))=atom.predicate.split_once(':').filter(|(l,_)|matches!(*l,"fr"|"de"))else{return Ok(Value::Null);};let lemma=if let Some(v)=rest.strip_prefix("preposition:"){v.split(':').next().unwrap_or(v)}else{rest};
 let pack=match control_language_structure::multilingual_pack::get(language,memory){Ok(Some(p))=>p,Ok(None)=>return Ok(Value::Null),Err(e)if e.starts_with("E_RESOURCE")=>return Ok(Value::Null),Err(e)=>return Err(e)};
 let Some(space)=&pack.model.semantic else{return Ok(Value::Null);};
 let forms=pack.surface["finiteVerbForms"][lemma].clone();let rep=space.representation(lemma);
 let form=text.split(|c:char|!c.is_alphabetic()).find(|w|space.lemmas(w).iter().any(|v|v==lemma));if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: multilingual lexical context".into());}
 Ok(json!({"language":language,"lexicalLemma":lemma,"observedSourceForm":form,"originalFiniteFormProfiles":forms,"nativeModelRevision":pack.model.revision,"sourceFitSha256":pack.surface["fitSha256"],"sourceRepresentationRevision":space.revision,"distributionalRepresentation":rep,"sourceCorpusEvidenceNotBilingualTruth":true,"parallelOriginalSourceCorrespondences":control_language_structure::parallel_lexical_bank::lookup(language,"en",lemma,Some("VERB")).unwrap_or(Value::Null),"externalModel":false}))
}
fn render(s:&Interaction,atom:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 if atom.negative||atom.arguments.len()!=2{return Ok(None);}let Some((language,lemma))=atom.predicate.split_once(':').filter(|(l,v)|matches!(*l,"fr"|"de")&&!v.contains(':'))else{return Ok(None);};
 let (Some(a),Some(b))=(atom.arguments[0].as_str(),atom.arguments[1].as_str())else{return Ok(None);};
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(pack)=control_language_structure::multilingual_pack::get(language,memory)?else{return Ok(None);};
 let subject=scoped_subject_label(s,a);let object=scoped_subject_label(s,b);
 let forms=control_language_structure::multilingual_surface::present_forms(&pack.surface,lemma,"3","Sing");
 let mut candidates=vec![];
 for form in forms{
  let Some(text)=control_language_structure::multilingual_surface::ordered_clause(&pack.surface,&subject,&form,&object)else{continue;};
  let Some(row)=read(s,&text,language,grant,cancel)?else{continue;};
  if row["meaning"]["atoms"]!=json!([atom]){continue;}
  let count=row["sourceEvidence"]["sourceAttestedCount"].as_u64().unwrap_or(0);
  candidates.push((count,text,row["sourceEvidence"].clone()));
 }
 candidates.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
 Ok(candidates.into_iter().next().map(|(_,text,replay)|json!({"text":text,"realizer":"native-corpus-multilingual-role-replay/1","meaning":{"act":"assert","atoms":[atom]},"sourceSurfaceEvidence":replay,"exactSemanticReplay":true,"externalModel":false})))
}
pub(super) fn render_original_atom(s:&Interaction,atom:&Atom,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{render(s,atom,grant,cancel)}
pub(super) fn reply(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<String>,String>{
 if !matches!(s.language.as_str(),"fr"|"de")||s.meaning["composition"]!=SCHEMA||s.answers["closureComplete"]!=true{return Ok(None);}
 let status=s.answers["status"].as_str().unwrap_or("");let german=s.language=="de";
 if s.meaning["act"]=="assert"&&status=="supported"{
  if let Some(original)=s.meaning["crossContextCorrection"]["originalText"].as_str(){
   return Ok(Some(if german{format!("Ich habe die frühere Aussage entsprechend Ihrer Korrektur berichtigt: {original}")}else{format!("J’ai corrigé la déclaration précédente conformément à votre précision : {original}")}));
  }
  return Ok(Some(if german{format!("Ich habe Ihre Aussage festgehalten: {}",s.text)}else{format!("J’ai retenu votre déclaration : {}",s.text)}));
 }
 if s.meaning["act"]!="query"{return Ok(None);}
 if status=="unknown"{return Ok(Some(if german{"Mir fehlen ausreichende Belege für diese Beziehung."}else{"Je ne dispose pas d’éléments suffisants pour établir cette relation."}.into()));}
 if status=="refuted"{return Ok(Some(if german{"Die verfügbaren Belege widersprechen dieser Beziehung."}else{"Les éléments dont je dispose contredisent cette relation."}.into()));}
 if status=="inconsistent"{return Ok(Some(if german{"Die verfügbaren Informationen widersprechen sich."}else{"Les informations disponibles se contredisent."}.into()));}
 if status!="supported"{return Ok(None);}
 let original=if let Some(rows)=s.meaning["roleEquivalenceTransfer"].as_array(){rows.first().map(|r|r["originalAtom"].clone()).unwrap_or(Value::Null)}else{s.meaning["atoms"][0].clone()};
 let Ok(query)=decode::<Atom>(&original,"foreign response projection")else{return Ok(None);};
 let mut names=BTreeSet::new();let mut realized=vec![];
 for row in s.answers["solutions"].as_array().into_iter().flatten().take(6){
  if let Ok(bindings)=decode::<Bindings>(&row["bindings"],"foreign query bindings"){
   for name in bindings.values().filter_map(Value::as_str){names.insert(scoped_subject_label(s,name));}
   let atom=semantic::substitute_atom(&query,&bindings)?;
   if let Some(text)=render(s,&atom,grant,cancel)?{if !realized.contains(&text){realized.push(text);}}
  }
 }
 if !realized.is_empty(){
  let text=realized.iter().filter_map(|r|r["text"].as_str()).collect::<Vec<_>>().join(" ");
  s.answers["foreignSurfaceRealization"]=json!(realized);return Ok(Some(text));
 }
 Ok(Some(if names.is_empty(){if german{"Ja, nach den vorliegenden Belegen.".into()}else{"Oui, d’après les informations établies.".into()}}else{format!("{}.",names.into_iter().collect::<Vec<_>>().join(", "))}))
}
