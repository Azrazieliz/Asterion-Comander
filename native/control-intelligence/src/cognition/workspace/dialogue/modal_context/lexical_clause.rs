//! Lexically governed clausal and nominal modalities. Native original
//! semantic categories and grammatical scope jointly identify the reading;
//! an embedded proposition is never asserted just because its matrix was
//! understood. The ordinary modal record retains exact scope and proof.
use super::*;

fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn role(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
pub(super) fn family(k:&str)->&str{match k{"necessity"|"optionality"=>"requirement","permission"|"prohibition"=>"authorization","capacity"=>"capacity","possibility"|"impossibility"=>"possibility","intention"=>"intention","expectation"=>"expectation",_=>k}}
fn nominal(graph:&Value,role_scope:&Value,text:&str)->Option<Value>{
 let ids=role_scope["sourceRoleScopeTokenIds"].as_array()?.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
 let mut tokens=graph["tokens"].as_array()?.iter().filter(|n|id(n).is_some_and(|v|ids.contains(&v))).collect::<Vec<_>>();
 if tokens.is_empty(){return None;}tokens.sort_by_key(|n|n["byteSpan"][0].as_u64().unwrap_or(0));
 if tokens.iter().any(|n|!matches!(pos(n),"PROPN"|"NOUN"|"PRON"|"ADJ"|"DET"|"ADP"|"NUM"|"PART")||matches!(role(n),"acl"|"ccomp"|"xcomp"|"advcl"|"conj")){return None;}
 let a=tokens.first()?["byteSpan"][0].as_u64()?as usize;let b=tokens.last()?["byteSpan"][1].as_u64()?as usize;
 if tokens.windows(2).any(|p|text.get(p[0]["byteSpan"][1].as_u64().unwrap_or(0)as usize..p[1]["byteSpan"][0].as_u64().unwrap_or(0)as usize).is_none_or(|v|!v.chars().all(char::is_whitespace))){return None;}
 let raw=text.get(a..b)?;Some(json!({"exactParticipantLabel":raw,"normalizedParticipantLabel":raw.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" "),"sourceLexicalRoleComponents":tokens.iter().filter(|n|!matches!(pos(n),"DET"|"ADP"|"PART")).map(|n|n["surface"].as_str().unwrap_or("")).collect::<Vec<_>>(),"originalByteSpan":[a,b],"actualOriginalRole":role_scope,"completeNominalSourceCoverage":true}))
}
fn projected(graph:&Value,scope:&Value,controller:Option<&Value>)->Option<Value>{
 let root=scope["embeddedClauseId"].as_u64()?;let mut selected=scope["originalContentTokenIds"].as_array()?.iter().filter_map(Value::as_u64).collect::<BTreeSet<_>>();
 let tokens=graph["tokens"].as_array()?;
 let markers=scope["actualOriginalComplementMarkers"].as_array().into_iter().flatten().map(|r|&r["originalMarker"]).collect::<Vec<_>>();
 for m in markers{let token=m["tokenId"].as_u64()?;let n=tokens.iter().find(|n|id(n)==Some(token))?;
  // Only an actual marker attached to the embedded predicate can be moved
  // into the matrix scope. Its source bytes remain in the parent receipt.
  if role(n)!="mark"||tokens.iter().any(|n|n["head"].as_u64()==Some(token)){return None;}selected.remove(&token);
 }
 let control=if let Some(row)=controller{let token=row["originalControllerRole"]["tokenId"].as_u64()?;selected.extend(row["actualOriginalControllerTokenIds"].as_array()?.iter().filter_map(Value::as_u64));Some(token)}else{None};
 let mut local=graph.clone();let mut rows=tokens.iter().filter(|n|id(n).is_some_and(|i|selected.contains(&i))).cloned().collect::<Vec<_>>();
 for n in &mut rows{if id(n)==Some(root){n["head"]=json!(0);n["relation"]=json!("root");}else if control.is_some()&&id(n)==control{n["head"]=json!(root);n["relation"]=json!("nsubj");}}
 local["root"]=json!(root);local["tokens"]=json!(rows);Some(local)
}
fn scope_key(scope:&Value)->String{json!([scope["matrixPredicateByteSpan"],scope["embeddedClauseId"],scope["actualOriginalAttachment"],scope["actualOriginalLexicalScopeCandidates"].as_object().map(|v|v.keys().collect::<Vec<_>>()),scope["actualOriginalMatrixNegation"],scope["actualPotentialSubjectControllers"],scope["contentMeaning"]["atoms"],scope["subjectRole"],scope["objectiveRole"]]).to_string()}
fn reads(s:&Interaction,model:&control_language_structure::StructureModel,pack:Option<&control_language_structure::multilingual_pack::Pack>,graph:&Value,rank:usize,memory:u64,bank:&mut control_language_structure::lexical_scope_semantics::Bank,c:&AtomicBool)->Result<Vec<Value>,String>{
 let mut out=vec![];
 for scope in control_language_structure::lexical_scope_semantics::project(model,graph,&s.text,s.source_text_origin_offset,bank,c)?{
  let Some(categories)=scope["actualOriginalLexicalScopeCandidates"].as_object()else{continue;};
  let category_rows=categories.iter().map(|(k,v)|(k.clone(),v.clone())).collect::<BTreeMap<_,_>>();
  let kinds=control_language_structure::lexical_scope_semantics::force_candidates(&category_rows,&["necessity","optionality","permission","prohibition","capacity","possibility","impossibility","intention","expectation"]);if kinds.is_empty(){continue;}
  // Communication/belief are independently retained competitors. They
  // cannot silently become permission simply because a modal reading fits.
  if categories.contains_key("communication")||categories.contains_key("belief"){continue;}
  let root=scope["matrixClauseId"].as_u64().unwrap_or(0);if !graph["tokens"].as_array().into_iter().flatten().any(|n|id(n)==Some(root)&&n["head"]==0){continue;}
  let matrix=&scope["actualOriginalMatrixRoleScope"];let subjects=matrix["argumentRoleWitnesses"].as_array().into_iter().flatten().filter(|r|r["actualRoleHead"]["predictedDependencyRole"]=="nsubj"&&r["independentEmbeddedClause"]!=true).collect::<Vec<_>>();
  let [subject]=subjects.as_slice()else{continue;};let Some(subject)=nominal(graph,subject,&s.text)else{continue;};
  if scope["actualOriginalNominalNegativeQuantifier"].as_array().is_some_and(|v|!v.is_empty()){continue;}let negative=scope["actualOriginalMatrixNegation"].as_array().is_some_and(|v|!v.is_empty());
  if kinds.iter().any(|k|k=="intention")&&subject["normalizedParticipantLabel"].as_str().is_some_and(|w|matches!(w,"i"|"je"|"ich"|"we"|"nous"|"wir")){continue;}
  if scope["originalMatrixPredicate"]["tag"].as_str().is_some_and(|t|t.contains("Mood=Imp")){continue;}
  let mut contents=vec![];let mut objective=Value::Null;
  if scope["actualOriginalAttachment"]=="nominal-object"{
   let Some(obj)=nominal(graph,&scope["actualOriginalNominalObjectRole"],&s.text)else{continue;};objective=obj;
   let a=Atom{predicate:"source_modal_constraint_scope".into(),arguments:vec![subject["normalizedParticipantLabel"].clone(),objective["normalizedParticipantLabel"].clone()],negative:false};if a.validate(true).is_err(){continue;}
   contents.push(json!({"act":"source-reported-modal-constraint","atoms":[a],"metadataScopeNotWorldOccurrence":true}));
  }else{
   let controls=scope["actualPotentialSubjectControllers"].as_array().cloned().unwrap_or_default();
   let choices=if scope["contentHasIndependentSubject"]==true{vec![None]}else{controls.iter().map(Some).collect::<Vec<_>>()};
   for controller in choices{
    let Some(local)=projected(graph,&scope,controller)else{continue;};
    let rows=if let Some(pack)=pack{foreign_roles::embedded_query(s,&model.language,pack,&local,rank)}else{open_dialogue::modal_content_candidates(s,model,&local,rank,memory,true,c)?};
    for row in rows{let m=&row["meaning"];let Ok(atoms)=decode::<Vec<Atom>>(&m["atoms"],"lexical modal embedded content")else{continue;};if atoms.is_empty()||atoms.iter().any(|a|a.validate(true).is_err()||a.predicate.starts_with("event_"))||row["unresolvedReference"].is_object(){continue;}
     let mut meaning=m.clone();if let Some(controller)=controller{meaning["actualOriginalControllerRole"]=controller.clone();}meaning["independentlyAdmittedEmbeddedRoleContent"]=json!(true);contents.push(meaning);
    }
   }
  }
  // An unresolved controller or finite embedded predicate remains an
  // attributed structural reading, not an invented agent or proposition.
  if contents.is_empty(){continue;}
  let mut unique=BTreeMap::new();for row in contents{unique.entry(json!([row["atoms"],row["actualOriginalControllerRole"]]).to_string()).or_insert(row);}
  let competing=unique.len()>1;
  for content in unique.into_values(){
   let state=if kinds.len()==1{match(kinds[0].as_str(),negative){("necessity",false)=>"required",("necessity",true)=>"not-required",("optionality",false)=>"optional",("optionality",true)=>"not-optional",("permission",false)=>"permitted",("permission",true)=>"permission-not-established-by-source",("prohibition",false)=>"prohibited",("prohibition",true)=>"not-prohibited",("capacity",false)=>"capable",("capacity",true)=>"not-capable",("possibility",false)=>"possible",("possibility",true)=>"not-possible",("impossibility",false)=>"impossible",("impossibility",true)=>"not-impossible",("intention",false)=>"intended",("intention",true)=>"not-intended",("expectation",false)=>"expected",("expectation",true)=>"not-expected",_=>"scope-ambiguous"}}else{"scope-ambiguous"};
   let mut row=scope.clone();row["modalOperator"]=json!(kinds[0]);row["possibleScopes"]=json!(kinds);row["constraintState"]=json!(state);row["actualMatrixSubjectRole"]=subject.clone();row["subjectRole"]=subject.clone();row["objectiveRole"]=objective.clone();row["contentMeaning"]=content;row["actualCompetingControllerReadings"]=json!(competing);row["possibleNegationScopes"]=json!(if negative{vec!["modal-operator-negated"]}else{vec!["none"]});row["originalQuestion"]=json!(s.text.trim_end().ends_with(['?','？']));row["conditionClause"]=json!(row["originalScopeGraph"]["scopeEdges"].as_array().into_iter().flatten().filter(|e|e["actualPredictedAttachment"]=="advcl").collect::<Vec<_>>());row["contentAssertedAsFact"]=json!(false);row["originalSourceObligationContract"]=control_language_structure::objective::source_contract_from_graph(model,&s.text,graph,&Value::Null).unwrap_or(Value::Null);out.push(row);
   if out.len()>=12{return Ok(vec![]);}
  }
 }
 Ok(out)
}
fn source_scope_same(a:&Value,b:&Value)->bool{
 if a["originalSourceLanguage"]!=b["originalSourceLanguage"]||a["actualOriginalAttachment"]!=b["actualOriginalAttachment"]||a["subjectRole"]["normalizedParticipantLabel"]!=b["subjectRole"]["normalizedParticipantLabel"]||a["objectiveRole"]["normalizedParticipantLabel"]!=b["objectiveRole"]["normalizedParticipantLabel"]{return false;}
 if a["conditionClause"].as_array().is_some_and(|v|!v.is_empty())||b["conditionClause"].as_array().is_some_and(|v|!v.is_empty()){return a["conditionClause"]==b["conditionClause"]&&a["contentMeaning"]["atoms"]==b["contentMeaning"]["atoms"];}
 a["contentMeaning"]["atoms"]==b["contentMeaning"]["atoms"]&&a["possibleScopes"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|x|b["possibleScopes"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|y|family(x)==family(y)))
}
pub(super) fn state_label(lang:&str,state:&str)->&'static str{match(lang,state){
 ("fr","required")=>"requis",("fr","not-required")=>"non requis",("fr","optional")=>"facultatif",("fr","not-optional")=>"non facultatif",("fr","permitted")=>"autorisé par la déclaration",("fr","prohibited")=>"interdit par la déclaration",("fr","not-prohibited")=>"non interdit par cette déclaration",("fr","permission-not-established-by-source")=>"non autorisé par cette déclaration",("fr","capable")=>"décrit comme réalisable",("fr","not-capable")=>"décrit comme non réalisable",("fr","possible")=>"possible",("fr","impossible"|"not-possible")=>"impossible",("fr","not-impossible")=>"non impossible",("fr","intended")=>"prévu",("fr","expected")=>"attendu",("fr","not-intended")=>"non prévu",("fr","not-expected")=>"non attendu",("fr",_)=>"de portée modale incertaine",
 ("de","required")=>"erforderlich",("de","not-required")=>"nicht erforderlich",("de","optional")=>"optional",("de","not-optional")=>"nicht optional",("de","permitted")=>"laut Aussage erlaubt",("de","prohibited")=>"laut Aussage verboten",("de","not-prohibited")=>"laut Aussage nicht verboten",("de","permission-not-established-by-source")=>"durch diese Aussage nicht erlaubt",("de","capable")=>"als machbar beschrieben",("de","not-capable")=>"als nicht machbar beschrieben",("de","possible")=>"möglich",("de","impossible"|"not-possible")=>"unmöglich",("de","not-impossible")=>"nicht unmöglich",("de","intended")=>"beabsichtigt",("de","expected")=>"erwartet",("de","not-intended")=>"nicht beabsichtigt",("de","not-expected")=>"nicht erwartet",("de",_)=>"modal nicht eindeutig",
 (_,"required")=>"required",(_,"not-required")=>"not required",(_,"optional")=>"optional",(_,"not-optional")=>"not optional",(_,"permitted")=>"reported as permitted",(_,"prohibited")=>"reported as prohibited",(_,"not-prohibited")=>"not prohibited by that statement",(_,"permission-not-established-by-source")=>"not permitted by that statement",(_,"capable")=>"reported as feasible",(_,"not-capable")=>"reported as not feasible",(_,"possible")=>"possible",(_,"impossible"|"not-possible")=>"impossible",(_,"not-impossible")=>"not impossible",(_,"intended")=>"intended",(_,"expected")=>"expected",(_,"not-intended")=>"not intended",(_,"not-expected")=>"not expected",_=>"modally ambiguous"
}}
fn content_surface(s:&Interaction,r:&Value,grant:&Value,c:&AtomicBool)->Result<Option<String>,String>{
 if r["actualOriginalAttachment"]=="nominal-object"{return Ok(r["objectiveRole"]["exactParticipantLabel"].as_str().map(str::to_owned));}
 let mut parts=vec![];for a in content_atoms(r){if a.predicate=="source_modal_constraint_scope"{continue;}let text=if s.language=="en"{realize_scoped_leaf(s,&json!(a),grant,c)?}else{surface_graph::realize_multilingual(s,&a,grant,c)?.and_then(|v|v["text"].as_str().map(str::to_owned))};let Some(t)=text else{return Ok(None);};parts.push(t.trim_end_matches(['.','?','!','。']).to_owned());}
 Ok((!parts.is_empty()).then(||parts.join(if s.language=="fr"{" et "}else if s.language=="de"{" und "}else{" and "})))
}
fn response(s:&Interaction,r:&Value,prior:&[Value],actual:&[Value],grant:&Value,c:&AtomicBool)->Result<String,String>{
 let lang=&s.language;let ask=r["originalQuestion"]==true;let surface=content_surface(s,r,grant,c)?;
 let subject=r["subjectRole"]["exactParticipantLabel"].as_str().unwrap_or("");let state=r["constraintState"].as_str().unwrap_or("scope-ambiguous");
 let mut answer=if ask{
  let states=prior.iter().filter_map(|row|row["reading"]["constraintState"].as_str()).collect::<BTreeSet<_>>();
  if states.is_empty(){match lang.as_str(){"fr"=>"Je n’ai pas de déclaration établie pour ce type de contrainte dans ce contexte.","de"=>"Für diese Art von Vorgabe liegt mir in diesem Kontext keine belegte Aussage vor.",_=>"I don't have an established statement for this kind of constraint in this context."}.to_owned()}
  else if states.len()>1{format!("{} {}",match lang.as_str(){"fr"=>"Les déclarations conservées ne concordent pas :","de"=>"Die festgehaltenen Aussagen stimmen nicht überein:",_=>"The retained statements disagree:"},states.iter().map(|k|state_label(lang,k)).collect::<Vec<_>>().join(" / "))}
  else{let state=state_label(lang,states.first().copied().unwrap_or("scope-ambiguous"));match lang.as_str(){"fr"=>format!("La déclaration précédente décrit ce contenu comme {state}."),"de"=>format!("Die frühere Aussage beschreibt diesen Inhalt als {state}."),_=>format!("The earlier statement describes that content as {state}.")}}
 }else{
  let state=state_label(lang,state);match lang.as_str(){"fr"=>format!("J’ai retenu la contrainte déclarée par ou concernant {subject} : {state}."),"de"=>format!("Ich habe die von oder über {subject} genannte Vorgabe festgehalten: {state}."),_=>format!("I've retained the stated constraint by or concerning {subject}: {state}.")}
 };
 if state=="scope-ambiguous"{let kinds=r["possibleScopes"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<Vec<_>>();if !kinds.is_empty(){answer.push_str(match lang.as_str(){"fr"=>" Les forces possibles sont : ","de"=>" Mögliche Modalitäten sind: ",_=>" The possible modal forces are: "});answer.push_str(&kinds.join(" / "));answer.push('.');}}
 if let Some(text)=surface{answer.push_str(" ");answer.push_str(&text);answer.push('.');}
 if r["conditionClause"].as_array().is_some_and(|v|!v.is_empty()){answer.push_str(match lang.as_str(){"fr"=>" La condition d’origine reste applicable ; elle n’est pas présumée vraie.","de"=>"Die ursprüngliche Bedingung bleibt erhalten; ihre Wahrheit wird nicht vorausgesetzt.",_=>"The original condition remains in scope; it is not assumed to be satisfied."});}
 for row in actual.iter().filter(|r|matches!(r["actualContentProof"]["status"].as_str(),Some("supported"|"refuted"|"inconsistent"))).take(2){
  let status=row["actualContentProof"]["status"].as_str().unwrap_or("unknown");answer.push_str(match(lang.as_str(),status){
   ("fr","supported")=>" Des éléments établissent le contenu lui-même, sans établir la modalité.",("fr","refuted")=>" Des éléments contredisent la réalisation du contenu, sans annuler la contrainte.",("fr",_)=>" Les éléments concernant le contenu se contredisent.",
   ("de","supported")=>" Der Inhalt selbst ist belegt; daraus folgt die Modalität nicht.",("de","refuted")=>" Belege widersprechen der Erfüllung; dadurch wird die Vorgabe nicht aufgehoben.",("de",_)=>" Die Belege zum Inhalt widersprechen sich.",
   (_,"supported")=>" Evidence supports the underlying occurrence, not the modal claim itself.",(_,"refuted")=>" Evidence contradicts the underlying occurrence; that does not cancel the constraint.",_=>" Evidence about the underlying occurrence is conflicting."
  });
 }
 Ok(answer)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if choose(s,grant,c)?{return Ok(true);}
 if !registered_utterance(&s.source)||!s.meaning.is_null()||s.text.len()>1024||s.text.char_indices().filter(|(i,ch)|matches!(*ch,'.'|'?'|'!'|'。'|'？')&&s.text[*i+ch.len_utf8()..].chars().next().is_none_or(char::is_whitespace)).count()>1{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if grant["work"].as_u64().unwrap_or(0)<128||memory/3<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let mut languages=super::super::automatic_language::candidates(s,grant)?.languages;if languages.is_empty()&&matches!(s.language.as_str(),"en"|"auto"){languages.push("en".into());}
 let mut bank=control_language_structure::lexical_scope_semantics::Bank::new(memory,grant["work"].as_u64().unwrap_or(0));let mut readings=BTreeMap::<String,(String,Value)>::new();
 for language in languages.iter().filter(|v|matches!(v.as_str(),"en"|"fr"|"de")){
  let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(language,memory)?};let model=if let Some(pack)=pack{&pack.model}else if language=="en"{control_language_structure::embedded::model(memory)?}else{continue;};
  let direct=control_language_structure::analyze(model,&s.text,memory,c)?;
  // Complete original role structure, not a word list, activates the more
  // expensive lexical acquisition. Keep ordinary single-clause predicates
  // on the incumbent if no modal source concept can be established.
  if !direct["tokens"].as_array().is_some_and(|v|v.iter().any(|n|matches!(role(n),"ccomp"|"xcomp"|"csubj"))){continue;}
  let first=reads(s,model,pack,&direct,0,memory/2,&mut bank,c)?;if first.is_empty(){continue;}
  for r in first{readings.entry(json!([language,scope_key(&r)]).to_string()).or_insert((language.clone(),r));}
  let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,4,6,memory/4,c)?;
  for(rank,row)in lattice["hypotheses"].as_array().into_iter().flatten().enumerate(){for r in reads(s,model,pack,&row["graph"],rank+1,memory/2,&mut bank,c)?{readings.entry(json!([language,scope_key(&r)]).to_string()).or_insert((language.clone(),r));if readings.len()>8{return Ok(false);}}}
 }
 if readings.is_empty(){return Ok(false);}
 let langs=readings.values().map(|(l,_)|l.as_str()).collect::<BTreeSet<_>>();if langs.len()!=1{return Ok(false);}let language=langs.first().unwrap().to_string();
 // Distinct actor/controller, modality and content alternatives must not
 // overwrite one another or get selected merely by recency.
 if readings.len()!=1{
  let original=std::mem::replace(&mut s.language,language.clone());let options=readings.into_values().map(|(_,r)|r).collect::<Vec<_>>();
  let mut labels=vec![];for r in &options{if let Some(content)=content_surface(s,r,grant,c)?{let state=state_label(&language,r["constraintState"].as_str().unwrap_or("scope-ambiguous"));labels.push(format!("{state}: {content}"));}}
  if labels.len()!=options.len(){s.language=original;return Ok(false);}
  let mut text=match language.as_str(){"fr"=>"Plusieurs portées du même énoncé restent possibles. Laquelle voulez-vous dire ?","de"=>"Mehrere Bedeutungen dieser Aussage bleiben möglich. Welche meinst du?",_=>"More than one scope of the statement remains possible. Which did you mean?"}.to_owned();
  for(i,label)in labels.iter().enumerate(){text.push_str(&format!("\n{}. {label}",i+1));}
  let pending=json!({"originalSource":s.source,"originalText":s.text,"originalSourceTextSha256":asterion_store::persistence::hash(s.text.as_bytes()),"originalLanguage":language,"originalTime":s.time,"actualChoices":options,"labels":labels,"externalEffectsAuthorized":false});
  s.discourse["pendingLexicalModalScopeChoice"]=json!({"body":pending,"digest":digest("control.lexical-modal-choice",&pending)?});
  s.meaning=json!({"act":"source-conversation-clarification","actualIndependentLexicalModalReadings":options,"originalUtteranceSource":s.source,"allOriginalScopeAlternativesPreserved":true,"externalEffectsAuthorized":false});
  s.answers=json!({"status":"source-lexical-modal-scope-ambiguous","actualIndependentLexicalModalReadings":options,"modalContentNotAssertedAsFact":true,"externalEffectsAuthorized":false});s.responses.push(json!({"text":text,"basis":"actual-original-lexical-scope-alternatives"}));s.phase="blocked".into();s.blocker=json!({"kind":"lexical-modal-scope-ambiguity"});s.pending=None;return Ok(true)
 }let(_,reading)=readings.into_values().next().unwrap();
 finish(s,reading,language,grant,c,None)
}
fn finish(s:&mut Interaction,reading:Value,language:String,grant:&Value,c:&AtomicBool,original_text:Option<String>)->Result<bool,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let previous=std::mem::replace(&mut s.language,language.clone());let ask=reading["originalQuestion"]==true;let atoms=content_atoms(&reading);let mut work=grant["work"].as_u64().unwrap_or(0).min(8192);
 let actual=actual_assessment(s,&atoms,&mut work,c)?;
 let mut rows=all_rows(s);let related=rows.iter().filter(|r|r["supersededBy"].is_null()&&r["revisionWithdrawn"]!=true&&source_scope_same(&reading,&r["reading"])).cloned().collect::<Vec<_>>();
 let answer=match response(s,&reading,&related,&actual,grant,c){Ok(v)=>v,Err(e)=>{s.language=previous;return Err(e);}};
 if !ask{
  let row=seal(json!({"schema":SCHEMA,"originalSource":s.source,"originalText":original_text.as_deref().unwrap_or(&s.text),"reading":reading,"actualContentAssessment":actual,"constraintRevision":Value::Null,"contentAssertedAsFact":false,"externalEffectsAuthorized":false}))?;
  rows.insert(0,row);rows.truncate(32);if crate::cognition::workspace::serialized_extent(&rows)?.saturating_mul(2)>memory{s.language=previous;return Ok(false);}s.discourse[FIELD]=json!(rows);
 }
 s.meaning=json!({"act":"source-modal-conversation","originalSource":s.source,"modalReading":reading,"sourceObligationContract":reading["originalSourceObligationContract"],"modalContentNotAssertedAsFact":true,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-lexical-modal-scope-understood","modalReading":reading,"actualRelatedModalConstraints":related,"actualUnderlyingContentAssessment":actual,"modalTruthIndependentlyEstablished":false,"permissionInferred":false,"externalEffectsAuthorized":false});
 s.responses.push(json!({"text":answer,"basis":"actual-original-lexical-clausal-modal-proof"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}

fn choose(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null(){return Ok(false);}let pending=s.discourse["pendingLexicalModalScopeChoice"].clone();let body=&pending["body"];
 if !body.is_object()||pending["digest"]!=digest("control.lexical-modal-choice",body)?{return Ok(false);}
 let Some(original)=body["originalSource"].as_str().filter(|v|registered_utterance(v))else{return Ok(false);};let Some(text)=body["originalText"].as_str().filter(|v|body["originalSourceTextSha256"]==asterion_store::persistence::hash(v.as_bytes()))else{return Ok(false);};
 let labels=body["labels"].as_array().cloned().unwrap_or_default();let Some(i)=select_option(&s.text,&labels)else{return Ok(false);};let Some(mut reading)=body["actualChoices"].as_array().and_then(|v|v.get(i)).cloned()else{return Ok(false);};
 // Exact source occurrence must still be retained, and any resolved role
 // referent must still have its actual live evidence after the clarification.
 if !super::super::conversation_graph::entries(s).iter().any(|r|r["originalSource"]==original&&r["originalText"]==text)||!super::super::referent_context::correction_references_live(s,&reading["contentMeaning"]){s.discourse.as_object_mut().map(|o|o.remove("pendingLexicalModalScopeChoice"));return Ok(false);}
 reading["actualPriorModalScopeReference"]=json!({"source":original,"selectionSource":s.source,"originalTextSha256":body["originalSourceTextSha256"],"actualChosenOriginalScope":i,"explicitOwnerChoice":true});
 s.discourse.as_object_mut().map(|o|o.remove("pendingLexicalModalScopeChoice"));
 let language=body["originalLanguage"].as_str().unwrap_or("en").to_owned();let old_time=s.time;if s.time.is_none(){s.time=decode(&body["originalTime"],"original modal question time")?;}
 let result=finish(s,reading,language,grant,c,Some(text.to_owned()));s.time=old_time;result
}
pub(super) fn pending_roots(s:&Interaction)->BTreeSet<String>{s.discourse["pendingLexicalModalScopeChoice"]["body"]["originalSource"].as_str().filter(|x|registered_utterance(x)).map(|v|BTreeSet::from([v.to_owned()])).unwrap_or_default()}
