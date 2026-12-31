//! Persistent source-qualified intent graph spanning conversation, projects,
//! hypotheses and goals. Desired conditions and hypothetical assumptions
//! never become facts. Separate competing readings can share a verified
//! answer without asserting that the owner's intended meaning is known.
use super::*;
const FIELD:&str="sourceSharedIntentContext";
const SCHEMA:&str="asterion.control.source-shared-intent-context/1";
#[path="intent_context/context_resume.rs"] mod context_resume;
#[path="intent_context/pragmatic_demand.rs"] mod pragmatic_demand;
#[path="intent_context/lifecycle.rs"] mod lifecycle;
#[path="intent_context/project_work.rs"] mod project_work;
#[path="intent_context/project_revision.rs"] mod project_revision;
#[path="intent_context/proposition_alignment.rs"] mod proposition_alignment;
pub(super) fn project_projection(v:Option<&Value>)->Result<Value,String>{project_work::projection(v)}
pub(super) fn project_first(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{project_work::begin(s,grant,cancel)}
pub(super) fn resume(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{context_resume::begin(s,grant,cancel)}
pub(super) fn group_original_pragmatic_demands(s:&Interaction,rows:&[Value])->Option<Vec<Value>>{pragmatic_demand::group_original_demands(s,rows)}
pub(super) fn validate_current_pragmatic_review(s:&Interaction,delivered:&str,grant:&Value,c:&AtomicBool)->Result<Option<Value>,String>{pragmatic_demand::validate_current(s,delivered,grant,c)}
pub(super) fn contextual_operation_observation(s:&Interaction)->Result<Value,String>{context_resume::contextual_operation_observation(s)}
pub(super) fn resume_document_reference(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{context_resume::begin_document_reference(s,grant,cancel)}
pub(super) fn choose_resume(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{context_resume::choose(s,grant,cancel)}
pub(super) fn surviving_resume(s:&Interaction,removed:&BTreeSet<String>)->Value{context_resume::surviving(s,removed)}
pub(super) fn surviving_propositional_alignment(s:&Interaction,removed:&BTreeSet<String>)->Value{proposition_alignment::surviving(s,removed)}
fn roots(v:&Value)->BTreeSet<String>{let mut out=BTreeSet::new();let mut agenda=vec![v];while let Some(v)=agenda.pop(){match v{Value::Object(m)=>for(k,v)in m{if matches!(k.as_str(),"source"|"originalSource"|"utteranceSource"|"taskSource"|"goalSource"|"scenarioSource"|"originalGoalSource"|"originalQuestionSource"|"actualOriginalOwnerConditionalSource"|"actualOriginalPriorGoalComponentSource"|"actualComponentOriginalSource"){if let Some(id)=v.as_str().filter(|v|!v.is_empty()){out.insert(id.into());}}else if matches!(k.as_str(),"sources"|"sourceRoots"|"meaningRoots"|"proofRoots"|"referenceSources"|"sourceDependencies"|"lastObservedProofRoots"|"fitSources"|"heldoutSources"){out.extend(v.as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));}else if !matches!(k.as_str(),"generatedFiles"|"code"|"program"|"response"){agenda.push(v);}},Value::Array(a)=>agenda.extend(a.iter()),_=>{}}}out}
fn pin(v:&Value)->Result<String,String>{let mut c=v.clone();c.as_object_mut().map(|o|o.remove("digest"));digest("control.shared-intent-row",&c)}
fn seal(mut v:Value)->Result<Value,String>{v["digest"]=json!(pin(&v)?);Ok(v)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["originalSource"].as_str().is_some_and(registered_utterance)&&v["digest"].as_str()==pin(v).ok().as_deref()&&v["externalEffectsAuthorized"]==false}
fn rows(s:&Interaction)->Vec<Value>{s.discourse[FIELD]["nodes"].as_array().into_iter().flatten().filter(|v|valid(v)).cloned().collect()}
fn atom(v:&Value)->Option<Atom>{decode::<Atom>(v,"source intent atom").ok().filter(|a|a.validate(false).is_ok())}
fn condition(a:Atom,kind:&str,source:Value)->Value{json!({"atom":a,"kind":kind,"originalSourceEvidence":source,"actualStatus":"unassessed","worldFactAsserted":false})}
fn add_condition(out:&mut Vec<Value>,a:Atom,kind:&str,source:Value){if !out.iter().any(|r|r["atom"]==json!(a)&&r["kind"]==kind){out.push(condition(a,kind,source));}}
fn compact_contract(v:&Value)->Value{v.clone()}

fn normalize(v:&str)->String{v.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()).to_lowercase()).filter(|v|!v.is_empty()).collect::<Vec<_>>().join(" ")}
fn entities(conditions:&[Value])->BTreeSet<String>{let mut e=BTreeSet::new();let actual=|v:&Value|v.as_str().filter(|x|!matches!(*x,"i"|"me"|"you"|"we"|"us")).map(str::to_owned);
 for c in conditions{if let Some(a)=atom(&c["atom"]){
  if a.predicate=="source_scoped_predication"{if let Some(roles)=a.arguments.get(1).and_then(|v|v["roles"].as_array()){for r in roles{let operand=&r["operand"];if matches!(operand["mode"].as_str(),Some("named-entity"|"source-resolved-entity"|"source-literal"|"exact-entity")){if let Some(v)=actual(&operand["term"]){e.insert(v);}}}}continue;}
  for(i,v)in a.arguments.iter().enumerate(){if a.predicate=="be"&&i>0||a.predicate=="event_argument"&&i!=2||matches!(a.predicate.as_str(),"event_relation"|"event_grammatical_tense"|"event_source_statement"){continue;}if let Some(v)=actual(v){e.insert(v);}}
 }}e}
#[path="intent_context/source_components.rs"] mod source_components;
fn original_nominal_mentions(s:&Interaction,row:&Value)->Vec<Value>{let history=source_components::History::new(s);source_components::nominals_indexed(s,row,&history)}
fn ingest(out:&mut BTreeMap<String,Value>,old:&[Value],kind:&str,source:&str,identity:&str,text:&str,conditions:Vec<Value>,contract:&Value,mut dependencies:BTreeSet<String>,origin:Value)->Result<(),String>{
 if !registered_utterance(source)||identity.is_empty()||text.is_empty(){return Ok(());}dependencies.insert(source.into());
 let prior=old.iter().find(|r|r["identity"]==identity&&r["kind"]==kind);
 let mut conditions=conditions;
 if let Some(prior)=prior{for c in &mut conditions{if let Some(previous)=prior["conditions"].as_array().into_iter().flatten().find(|r|r["atom"]==c["atom"]&&r["kind"]==c["kind"]&&r["qualifiedCanonicalReading"]==c["qualifiedCanonicalReading"]){if c["actualStatus"]=="unassessed"{c["actualStatus"]=previous["actualStatus"].clone();c["lastObservedProofRoots"]=previous["lastObservedProofRoots"].clone();c["lastAssessedRevision"]=previous["lastAssessedRevision"].clone();}if c["actualReassessmentPending"].is_null(){c["actualReassessmentPending"]=previous["actualReassessmentPending"].clone();}}}}
 let row=seal(json!({"schema":SCHEMA,"identity":identity,"kind":kind,"originalSource":source,"originalText":text,"originalTextSha256":asterion_store::persistence::hash(text.as_bytes()),"originalSourceObligationContract":compact_contract(contract),"originalSourceLanguage":origin["originalSourceLanguage"].as_str().or_else(||prior.and_then(|r|r["originalSourceLanguage"].as_str())),"sourceRoots":dependencies,"conditions":conditions,"entities":entities(&conditions),"actualOrigin":origin,"lastReassessment":prior.map(|r|r["lastReassessment"].clone()).unwrap_or_default(),"worldFactsAsserted":false,"externalEffectsAuthorized":false}))?;
 if valid(&row){out.insert(format!("{kind}:{identity}"),row);}Ok(())
}
fn rebuild(s:&Interaction,old:&[Value])->Result<Vec<Value>,String>{
 let history=source_components::History::new(s);let mut out=BTreeMap::new();
 for r in s.discourse["sourceSemanticTaskContinuity"].as_array().into_iter().flatten(){
  let(Some(src),Some(id),Some(text))=(r["taskSource"].as_str(),r["taskIdentity"].as_str(),r["originalObjective"].as_str())else{continue;};
  let mut conditions=vec![];for c in r["conditions"].as_array().into_iter().flatten(){if let Some(a)=atom(&c["atom"]){let mut v=condition(a,c["kind"].as_str().unwrap_or("original-task-condition"),c["originalSourceEvidence"].clone());v["qualifiedCanonicalReading"]=c["qualifiedCanonicalReading"].clone();v["actualOriginalConditionIdentity"]=c["actualOriginalConditionIdentity"].clone();if let Some(status)=c["lastActualStatus"].as_str(){v["actualStatus"]=json!(status);}v["lastObservedProofRoots"]=json!(roots(&c["lastActualProof"]));v["lastAssessedRevision"]=c["lastActualProofRevision"].clone();if let Some(id)=c["actualOriginalConditionIdentity"].as_str(){v["actualReassessmentPending"]=json!(r["actualPendingConditionReassessments"].get(id).is_some());}conditions.push(v);}}
  ingest(&mut out,old,"task",src,id,text,conditions,&r["originalSourceObligationContract"],roots(r),json!({"originalSourceLanguage":r["sourceLanguage"],"taskKind":r["taskKind"],"taskState":r["originalTaskState"],"taskReceiptIdentity":r["originalTaskReceiptIdentity"],"lastNativeTaskReassessment":r["lastReassessment"],"actualOriginalTaskScopeDag":r["actualOriginalTaskScopeDag"],"actualCurrentTaskScopeAssessment":r["actualCurrentTaskScopeAssessment"]}))?;
 }
 for r in s.discourse["sourceGoalAgenda"].as_array().into_iter().flatten(){
  let(Some(src),Some(id))=(r["goalSource"].as_str(),r["agendaIdentity"].as_str().or(r["agendaIdentitySource"].as_str()))else{continue;};let text=r["goalComponents"].as_array().into_iter().flatten().filter_map(|v|v["text"].as_str()).collect::<Vec<_>>().join(" + ");
  let mut c=vec![];for a in r["goals"].as_array().into_iter().flatten().filter_map(atom){add_condition(&mut c,a,"desired-goal-condition",json!({"goalSource":src,"originalGoalComponents":r["goalComponents"]}));}
  for route in r["alternatives"].as_array().into_iter().flatten().filter(|v|v["sourceProofGraph"]["independentProofVerified"]==true){for a in route["unobservedPrerequisites"].as_array().into_iter().flatten().filter_map(atom){add_condition(&mut c,a,"provisional-route-prerequisite",json!({"goalSource":src,"sourceRoots":route["sourceRoots"],"conditionalRoute":true}));}}
  let contract=source_components::goal_contract_indexed(s,r,&history);
  ingest(&mut out,old,"goal",src,id,&text,c,&contract,roots(r),json!({"originalSourceLanguage":r["originalLanguage"],"goalState":r["state"],"agendaIdentitySource":r["agendaIdentitySource"],"agendaIdentity":id,"lastObservedGoalProgress":r["observedGoalProgress"],"actualOriginalGoalPurposeCoverage":r["actualOriginalGoalPurposeCoverage"],"actualSourceGoalPurposeClarificationProposals":goal_deliberation::guarded_goal_record(s,src,&json!(id)).map(|r|goal_deliberation::verified_goal_clarification_rows(s,&r)).unwrap_or_default()}))?;
 }
 for r in s.discourse["sourceDialoguePurposes"].as_array().into_iter().flatten(){
  let(Some(src),Some(id),Some(text))=(r["originalSource"].as_str(),r["queryIdentity"].as_str(),r["originalText"].as_str())else{continue;};
  let mut c=vec![];for a in r["query"]["atoms"].as_array().into_iter().flatten().filter_map(atom){add_condition(&mut c,a,"question-content",json!({"originalQuestionSource":src,"originalQuery":r["query"]}));}
  ingest(&mut out,old,"question",src,id,text,c,&r["query"]["sourceObligationContract"],roots(r),json!({"originalSourceLanguage":r["originalLanguage"],"queryAct":r["query"]["act"],"lastOutcome":r["lastOutcome"],"originalTime":r["originalTime"]}))?;
 }
 // Reported modal content participates in the same intent and project
 // graph without asserting occurrence, capacity, permission or obligation
 // as world truth. Actual proof of a content proposition is a separate
 // condition assessment and cannot promote its unresolved modal force.
 for r in modal_context::rows(s){
  let(Some(src),Some(text))=(r["originalSource"].as_str(),r["originalText"].as_str())else{continue;};
  let mut c=vec![];for a in r["reading"]["contentMeaning"]["atoms"].as_array().into_iter().flatten().filter_map(atom){if !a.predicate.starts_with("event_"){add_condition(&mut c,a,"reported-modal-content",json!({"originalSource":src,"possibleModalScopes":r["reading"]["possibleScopes"],"possibleNegationScopes":r["reading"]["possibleNegationScopes"],"contentProofDoesNotEstablishModalForce":true}));}}
  ingest(&mut out,old,"modal",src,src,text,c,&r["reading"]["originalSourceObligationContract"],roots(&r),json!({"originalSourceLanguage":r["reading"]["sourceLanguage"],"originalModalReading":r["reading"],"actualUnderlyingContentAssessment":r["actualContentAssessment"],"modalTruthEstablished":false,"permissionsOrExecutionInferred":false}))?;
 }
 for r in conditional_goal::rows(s){
  let(Some(src),Some(text))=(r["originalSource"].as_str(),r["originalText"].as_str())else{continue;};let reading=&r["conditionalGoalReading"];let mut c=vec![];
  for a in reading["desiredContent"]["atoms"].as_array().into_iter().flatten().filter_map(atom){add_condition(&mut c,a,"conditional-desired-goal-content",json!({"originalSource":src,"originalVolitionalScope":reading["originalVolitionalMatrix"],"matrixNegated":reading["matrixNegated"]}));}
  for guard in reading["scopedGuards"].as_array().into_iter().flatten(){for a in guard["content"]["atoms"].as_array().into_iter().flatten().filter_map(atom){add_condition(&mut c,a,"original-conditional-goal-guard",json!({"originalSource":src,"originalScopeEdge":guard["originalScopeEdge"],"guardNotExecutionAuthority":true}));}}
  for relation in reading["actualOriginalAdditionalGoalRelations"].as_array().into_iter().flatten(){for a in relation["content"]["atoms"].as_array().into_iter().flatten().filter_map(atom){add_condition(&mut c,a,"original-goal-related-content",json!({"originalSource":src,"originalRelationScopeEdge":relation["originalRelationScopeEdge"],"actualRelatedContentNotGoalFulfillment":true}));}}
  let id=r["conditionalGoalIdentity"].as_str().unwrap_or(src);ingest(&mut out,old,"conditional-goal",src,id,text,c,&reading["originalSourceObligationContract"],roots(&r),json!({"conditionalGoalIdentity":id,"originalSourceLanguage":r["originalLanguage"],"originalConditionalGoal":reading,"currentConditionalGoalAssessment":r["currentAssessment"],"actualGoalOrExecutionNotEstablished":true}))?;
 }
 // Explicit counterfactual assumptions are scoped to their original scenario,
 // never inserted into ordinary knowledge or merely guessed from wording.
 if s.meaning["act"]=="counterfactual-query"&&registered_utterance(&s.source){
  let src=s.meaning["scenarioSource"].as_str().unwrap_or(&s.source);let mut c=vec![];
  for a in s.meaning["assumptions"].as_array().into_iter().flatten().filter_map(atom){add_condition(&mut c,a,"explicit-hypothetical-assumption",json!({"scenarioSource":src,"sourceEvidence":s.meaning["scenarioSourceEvidence"]}));}
  for a in s.meaning["atoms"].as_array().into_iter().flatten().filter_map(atom){add_condition(&mut c,a,"hypothetical-query-content",json!({"scenarioSource":src,"originalQuerySource":s.source}));}
  let text=old.iter().find(|r|r["kind"]=="scenario"&&r["identity"]==src).and_then(|r|r["originalText"].as_str()).unwrap_or(&s.text);
  ingest(&mut out,old,"scenario",src,src,text,c,&s.meaning["sourceObligationContract"],roots(&s.meaning),json!({"queryStatus":s.answers["status"],"factualContextUnmodified":true}))?;
 }
 // Document questions have original scope, not necessarily native
 // propositional atoms. Keep the actual exact source selection and request
 // identity so topic return can re-read the same currently granted sources.
 if let Some(focus)=super::super::document_question_dialogue::current_document_objective(s){
  let identity=digest("control.original-document-question-intent",&json!([s.source,s.source_text_origin_offset,s.text,focus["originalAdmittedSourcePins"]]))?;
  let mut dependencies=BTreeSet::from([s.source.clone()]);dependencies.extend(focus["originalAdmittedSourcePins"].as_array().into_iter().flatten().filter_map(|p|p["sourceRoot"].as_str()).map(str::to_owned));
  ingest(&mut out,old,"document-question",&s.source,&identity,&s.text,vec![],&s.meaning["sourceObligationContract"],dependencies,json!({"originalSourceLanguage":focus["originalRequestLanguage"],"documentFocus":focus,"actualAnswerStatus":s.answers["status"],"sourceCoverageComplete":s.answers["sourceCoverageComplete"],"documentTruthNotEstablished":true,"readOnlyObjective":true}))?;
 }
 // Retain original scenarios and unresolved readings even after an unrelated
 // topic. Task and goal identities are independently rebuilt from live records.
 for r in old.iter().filter(|r|matches!(r["kind"].as_str(),Some("scenario"|"competing-interpretations"|"document-question"))){let key=format!("{}:{}",r["kind"].as_str().unwrap_or(""),r["identity"].as_str().unwrap_or(""));out.entry(key).or_insert(r.clone());}
 let mut all=out.into_values().collect::<Vec<_>>();for row in &mut all{if row["originalSourceLanguage"].as_str().is_none_or(|v|!matches!(v,"en"|"fr"|"de"|"ja")){if let Some(language)=row["originalSource"].as_str().and_then(|source|history.language(s,source)){row["originalSourceLanguage"]=json!(language);*row=seal(row.clone())?;}}let mentions=source_components::nominals_indexed(s,row,&history);row["actualOriginalNominalRoleMentions"]=json!(mentions);*row=seal(row.clone())?;}all.sort_by_key(|r|(r["originalSource"]!=s.source,if r["kind"]=="task"||r["kind"]=="goal"{0}else if r["kind"]=="scenario"{1}else{2},r["originalSource"].as_str().map(|id|history.chronology(id)).unwrap_or(usize::MAX)));Ok(all)
}
fn relation_key(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
/// Shared exact dependency frontier for current assertion/correction
/// across retained questions, plans, reports and goals. Every reachable
/// relation shape is visited once, regardless of chain depth. The actual
/// proof for any affected objective remains independently re-evaluated.
pub(super) fn changed(s:&Interaction)->BTreeSet<(String,usize)>{super::discourse_purpose::condition_changed_signatures(s)}
fn effective_condition(v:&Value)->Option<Atom>{atom(v.get("qualifiedCanonicalReading").and_then(|r|r.get("atom")).filter(|v|!v.is_null()).unwrap_or(&v["atom"]))}
fn condition_key(a:&Atom)->String{if a.predicate=="source_scoped_predication"{super::scoped_predication::scoped_atom_neutral_key(a)}else{a.key()}}
fn graph_links(rows:&[Value])->Vec<Value>{
 let mut source_index=BTreeMap::<String,Vec<usize>>::new();let mut condition_index=BTreeMap::<String,BTreeSet<usize>>::new();let mut condition_rows=vec![];
 for(i,row)in rows.iter().enumerate(){if let Some(source)=row["originalSource"].as_str(){source_index.entry(source.into()).or_default().push(i);}
  let mut atoms=vec![];for v in row["conditions"].as_array().into_iter().flatten(){for a in [atom(&v["atom"]),effective_condition(v)].into_iter().flatten(){if !atoms.contains(&a){atoms.push(a);}}}
  for a in &atoms{condition_index.entry(condition_key(a)).or_default().insert(i);}condition_rows.push(atoms);
 }
 let mut dependencies=BTreeSet::new();for(i,row)in rows.iter().enumerate(){for source in row["sourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str){if row["originalSource"]==source{continue;}for j in source_index.get(source).into_iter().flatten(){if i!=*j{dependencies.insert((i,*j));}}}}
 let mut edges=dependencies.iter().map(|(i,j)|json!({"from":rows[*i]["identity"],"to":rows[*j]["identity"],"kind":"actual-source-dependency","reassessmentPropagates":true})).collect::<Vec<_>>();
 let mut shared=BTreeMap::<(usize,usize),BTreeSet<String>>::new();let mut opposing=BTreeMap::<(usize,usize),BTreeSet<String>>::new();
 for(i,atoms)in condition_rows.iter().enumerate(){for a in atoms{let key=condition_key(a);for j in condition_index.get(&key).into_iter().flatten().filter(|j|**j>i){if !dependencies.contains(&(i,*j))&&!dependencies.contains(&(*j,i)){shared.entry((i,*j)).or_default().insert(key.clone());}}
  let opposite=condition_key(&a.opposite());for j in condition_index.get(&opposite).into_iter().flatten().filter(|j|**j>i){if !dependencies.contains(&(i,*j))&&!dependencies.contains(&(*j,i)){opposing.entry((i,*j)).or_default().insert(opposite.clone());}}
 }}
 edges.extend(shared.into_iter().map(|((i,j),common)|json!({"from":rows[i]["identity"],"to":rows[j]["identity"],"kind":"shared-exact-proposition","conditionKeys":common,"reassessmentPropagates":true,"worldTruthNotEstablished":true})));
 edges.extend(opposing.into_iter().map(|((i,j),common)|json!({"from":rows[i]["identity"],"to":rows[j]["identity"],"kind":"opposed-intent-conditions","conditionKeys":common,"conflictRequiresInterpretation":true,"goalConflictNotWorldFact":true})));edges
}
fn projection(m:&Value)->Option<query::Projection>{match m["act"].as_str()?{"query"=>Some(query::Projection::Bindings),"count-query"=>Some(query::Projection::DistinctCount),"alternative-query"=>Some(query::Projection::GroundedAlternatives),_=>None}}
fn read_candidates(s:&Interaction)->Vec<Value>{
 let mut out=BTreeMap::new();
 let add=|out:&mut BTreeMap<String,Value>,m:&Value,w:&Value|{if projection(m).is_some()&&atoms(m).ok().is_some_and(|v|!v.is_empty()&&true){let key=json!([m,digest("control.source-intent-candidate-witness",w).ok()]).to_string();out.entry(key).or_insert(json!({"meaning":m,"originalWitness":{"sourceCoverage":w["completeSourceCoverage"],"surfaceReplayed":w["surfaceReplayed"],"originalStructureRank":w["originalStructureRank"],"sourceRoles":w["sourceRoles"],"sourceRoots":roots(w),"originalWitnessDigest":digest("control.source-intent-candidate-witness",w).ok()}}));}};
 if s.discourse["pendingAcquiredMeaning"]["body"]["originalSource"]==s.source{for r in s.discourse["pendingAcquiredMeaning"]["body"]["choices"].as_array().into_iter().flatten(){let w=&r["interpretation"];if w["surfaceReplayed"]==true||w["editorialReplay"]["originalRestored"]==true{add(&mut out,&w["meaning"],w);}}}
 if s.discourse["pendingConversationIntent"]["source"]==s.source{for r in s.discourse["pendingConversationIntent"]["alternatives"].as_array().into_iter().flatten(){add(&mut out,&r["meaning"],r);}}
 if s.discourse["pendingMultilingualReferenceChoice"]["source"]==s.source{for r in s.discourse["pendingMultilingualReferenceChoice"]["choices"].as_array().into_iter().flatten(){add(&mut out,&r["reading"]["meaning"],r);}}
 if s.discourse["pendingOpenDialogueFrame"]["body"]["source"]==s.source{for r in s.discourse["pendingOpenDialogueFrame"]["body"]["choices"].as_array().into_iter().flatten(){let w=&r["candidate"];if w["completeSourceCoverage"]==true&&w["lexicalEvidence"]["sourceAttestedVerb"]==true{add(&mut out,&w["meaning"],w);}}}
 out.into_values().collect()
}
fn invariant_text(language:&str,result:&Value)->String{
 match result["kind"].as_str(){
  Some("grounded")=>match(language,result["commonStatus"].as_str()){("fr",Some("supported"))=>"oui".into(),("fr",_)=>"non".into(),("de",Some("supported"))=>"ja".into(),("de",_)=>"nein".into(),("ja",Some("supported"))=>"はい".into(),("ja",_)=>"いいえ".into(),(_,Some("supported"))=>"yes".into(),_=>"no".into()},
  Some("verified-match-count")=>match language{"fr"=>format!("{} correspondances vérifiées (pas un total exhaustif)",result["count"]),"de"=>format!("{} belegte Übereinstimmungen (keine Gesamtzahl)",result["count"]),"ja"=>format!("確認できた一致は{}件（総数ではない）",result["count"]),_=>format!("{} verified matches, not an exhaustive total",result["count"])},
  Some("common-supported-bindings")=>result["actualSharedBindingTuples"].as_array().into_iter().flatten().map(|tuple|tuple.as_object().map(|r|r.iter().map(|(k,v)|{let value=v.as_str().map(str::to_owned).unwrap_or_else(||v.to_string());if r.len()==1{value}else{format!("{k}: {value}")}}).collect::<Vec<_>>().join("; ")).unwrap_or_else(||tuple.to_string())).collect::<Vec<_>>().join(", "),
  Some("grounded-alternative-outcomes")=>result["actualSharedAlternativeOutcomes"].as_array().into_iter().flatten().map(|r|{let status=match(language,r["status"].as_str()){("fr",Some("supported"))=>"étayée",("fr",_)=>"contredite",("de",Some("supported"))=>"belegt",("de",_)=>"widerlegt",("ja",Some("supported"))=>"根拠あり",("ja",_)=>"反証あり",(_,Some("supported"))=>"supported",_=>"contradicted"};format!("{}: {status}",r["actualOriginalAlternative"])}).collect::<Vec<_>>().join("; "),
  _=>String::new()
 }
}
fn historical_change(language:&str,original:&str,old:&Value,next:&Value)->Option<String>{
 let before=invariant_text(language,old);let now=invariant_text(language,next);if before.is_empty()&&now.is_empty(){return None;}
 Some(match(language,before.is_empty(),now.is_empty()){
  ("fr",_,true)=>format!("Pour ta question précédente « {original} », les preuves actuelles ne permettent plus d'établir la même réponse dans toutes les lectures conservées. La réponse antérieure ({before}) doit être réexaminée."),
  ("de",_,true)=>format!("Bei deiner früheren Frage „{original}“ belegen die aktuellen Nachweise nicht mehr dieselbe Antwort in allen erhaltenen Lesarten. Die frühere Antwort ({before}) muss neu beurteilt werden."),
  ("ja",_,true)=>format!("以前の質問「{original}」では、保持したすべての解釈に共通する答えを現在の根拠から確定できなくなりました。以前の答え（{before}）は再検討が必要です。"),
  (_,_,true)=>format!("For your earlier question “{original}”, the current evidence no longer establishes the same result across every retained reading. The previous answer ({before}) needs reconsideration."),
  ("fr",true,false)=>format!("Pour « {original} », toutes les lectures conservées étayent maintenant : {now}. Le sens précis reste ouvert."),
  ("de",true,false)=>format!("Für „{original}“ stützen jetzt alle erhaltenen Lesarten: {now}. Die beabsichtigte Lesart bleibt offen."),
  ("ja",true,false)=>format!("「{original}」では、保持したすべての解釈が現在支持する答えは：{now}。意図した解釈は未確定です。"),
  (_,true,false)=>format!("For “{original}”, every retained reading now supports: {now}. Your intended meaning is still open."),
  ("fr",false,false)=>format!("Pour « {original} », le résultat commun aux lectures conservées est passé de {before} à {now}."),
  ("de",false,false)=>format!("Für „{original}“ änderte sich das gemeinsame Ergebnis der erhaltenen Lesarten von {before} zu {now}."),
  ("ja",false,false)=>format!("「{original}」では、保持した解釈に共通する答えが {before} から {now} に変わりました。"),
  (_,false,false)=>format!("For “{original}”, the result shared by the retained readings changed from {before} to {now}.")
 })
}
fn reconcile(s:&mut Interaction,rows:&mut Vec<Value>,grant:&Value,remaining:&mut u64,cancel:&AtomicBool)->Result<(),String>{
 // Owner selection identifies the original source scope and the exact
 // complete semantic branch. Same predicate/atoms with a different
 // projection, exclusion or additional clause is not the selected meaning.
 let clarification=&s.meaning["clarifiedBy"];let selected_original=clarification["source"].as_str().filter(|v|registered_utterance(v));
 if let Some(original)=selected_original{
  let original_hash=clarification["originalTextSha256"].as_str().or_else(||clarification["originalUtteranceSha256"].as_str());
  let selection=s.interpretations.as_array().and_then(|v|v.first());
  let derived_selection=selection.and_then(|v|if v["ownerConfirmedSourceHypothesis"]==true{v["sourceSemanticHypothesis"].get("meaningHypothesis")}else if v["ownerConfirmed"]==true{v["sourceOpenFrame"].get("meaning")}else{None}).filter(|v|v.is_object()).and_then(|v|digest("control.acquired-choice-meaning",v).ok());
  let selected_digest=clarification["actualOriginalSelectedMeaningDigest"].as_str().or_else(||selection.and_then(|v|v["originalAcquiredMeaningDigest"].as_str())).or(derived_selection.as_deref());
  for r in rows.iter_mut().filter(|r|r["kind"]=="competing-interpretations"&&r["originalSource"]==original&&original_hash.is_some_and(|sha|r["originalTextSha256"]==sha)){
   let portfolio=&r["actualOrigin"]["actualOriginalQualifiedMeaningPortfolio"]["body"];if clarification["actualOriginalSourceOriginOffset"].is_number()&&clarification["actualOriginalSourceOriginOffset"]!=portfolio["actualOriginalSourceOriginOffset"]{continue;}
   let exact=|v:&Value|selected_digest.is_some_and(|id|v["meaningDigest"]==id||v["equivalentOriginalMeaningReadings"].as_array().is_some_and(|p|p.iter().any(|q|q["meaningDigest"]==id)));
   let matches=portfolio["actualOriginalReadings"].as_array().into_iter().flatten().filter(|v|exact(v)).count();
   if matches==1{r["actualOrigin"]["ownerMeaningResolved"]=json!(true);r["actualOrigin"]["selectedMeaning"]=s.meaning.clone();r["actualOrigin"]["selectionSource"]=json!(s.source);let mut deps=roots(r);deps.insert(s.source.clone());r["sourceRoots"]=json!(deps);*r=seal(r.clone())?;}
  }
 }
 // Consume the same exact portfolio produced by ordinary skeptical
 // interpretation, including current complete or partially proved scopes.
 // Do not solve an independent weaker flattened query a second time.
 let current=super::super::semantic_choice::take_current_qualified_portfolios(s);
 let has_qualified=!current.is_empty();
 for record in current{
  let portfolio=&record["portfolio"];let body=&portfolio["body"];let state=&record["evaluation"];let Some(original_text)=body["actualOriginalSourceText"].as_str()else{continue;};if body["actualOriginalSource"]!=s.source||!body["actualOriginalReadings"].is_array(){continue;}
  let id=digest("control.source-qualified-competing-intent",&json!([s.source,body["actualOriginalSourceOriginOffset"],portfolio["digest"]]))?;
  let candidates=body["actualOriginalReadings"].as_array().into_iter().flatten().map(|r|json!({"meaning":r["meaning"],"meaningDigest":r["meaningDigest"],"actualOriginalSourceQualification":r["actualCanonicalOriginalQuery"]})).collect::<Vec<_>>();
  let mut conditions=vec![];for r in &candidates{for a in atoms(&r["meaning"]).unwrap_or_default(){add_condition(&mut conditions,a,"competing-interpretation-content",json!({"originalSource":s.source,"actualOriginalCandidateMeaningDigest":r["meaningDigest"],"candidateMeaning":r["meaning"]}));}}
  let mut deps=roots(portfolio);deps.extend(roots(state));let evaluation=&state["body"];
  let mut map=BTreeMap::new();ingest(&mut map,rows,"competing-interpretations",&s.source,&id,original_text,conditions,&Value::Null,deps,json!({"candidateReadings":candidates,"actualOriginalQualifiedMeaningPortfolio":portfolio,"actualCurrentQualifiedMeaningProofState":state,"actualLastCompletedCommonOutcome":if evaluation["allNativeQueriesCompleted"]==true{evaluation["commonVerifiedResult"].clone()}else{Value::Null},"actualPendingNativeReassessment":evaluation["allNativeQueriesCompleted"]!=true,"originalSourceLanguage":body["actualOriginalSourceLanguage"],"originalLanguage":body["actualOriginalSourceLanguage"],"originalTime":body["actualOriginalSourceTime"],"meaningChosen":false,"actualOriginalMeaningNotSelectedByProof":true}))?;
  rows.retain(|r|r["identity"]!=id);rows.extend(map.into_values());
 }
 // Other existing clarification producers do not all establish complete
 // native source coverage. Preserve their actual alternatives, but not a
 // fabricated invariant result from dropping their unrepresented scope.
 if !has_qualified{let candidates=read_candidates(s);if candidates.len()>1{
  let id=digest("control.source-unqualified-competing-intent",&json!([s.source,s.source_text_origin_offset,s.text]))?;let mut conditions=vec![];for r in &candidates{for a in atoms(&r["meaning"]).unwrap_or_default(){add_condition(&mut conditions,a,"competing-interpretation-content",json!({"originalSource":s.source,"candidateMeaning":r["meaning"]}));}}
  let mut map=BTreeMap::new();ingest(&mut map,rows,"competing-interpretations",&s.source,&id,&s.text,conditions,&Value::Null,roots(&json!(candidates)),json!({"candidateReadings":candidates,"actualIndependentCanonicalMeaningPortfolioNotEstablished":true,"originalLanguage":s.language,"originalTime":s.time,"meaningChosen":false}))?;
  rows.retain(|r|r["identity"]!=id);rows.extend(map.into_values());
 }}
 let changed=changed(s);let correction=matches!(s.meaning["act"].as_str(),Some("assert"|"rule"|"source-composed-conditional-declaration"|"role-equivalence-teaching"|"source-owner-lexical-definition"))||!s.revision_receipt.is_null();let mut active=vec![];
 for (i,r) in rows.iter_mut().enumerate(){if r["kind"]!="competing-interpretations"||r["originalSource"]==s.source||r["actualOrigin"]["ownerMeaningResolved"]==true{continue;}
  let affected=correction&&r["conditions"].as_array().into_iter().flatten().filter_map(|v|effective_condition(v)).any(|a|super::condition_revalidation::affected(&a,&changed));let pending=r["actualOrigin"]["actualPendingNativeReassessment"]==true;
  if !affected&&!pending{continue;}
  if !r["actualOrigin"]["actualOriginalQualifiedMeaningPortfolio"].is_object(){if affected{r["actualOrigin"]["actualLegacyOrUnqualifiedProofNotReused"]=json!(true);*r=seal(r.clone())?;}continue;}
  r["actualOrigin"]["actualPendingNativeReassessment"]=json!(true);*r=seal(r.clone())?;active.push(i);
 }
 // Independent original portfolio scopes may use exact focused native
 // closure even while unrelated knowledge remains unfinished. Record
 // pending originals first; a resource/cancellation boundary cannot
 // silently lose the correction's actual affected earlier inquiry.
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let mut demand=BTreeMap::<String,Atom>::new();let mut contextual=false;
 for &i in &active{let(atoms,local)=super::super::semantic_choice::qualified_portfolio_demands(s,&rows[i]["actualOrigin"]["actualOriginalQualifiedMeaningPortfolio"])?;contextual|=local;for a in atoms{demand.entry(a.key()).or_insert(a);}}
 if !active.is_empty()&&!demand.is_empty()&&*remaining>0&&!cancel.load(Ordering::Acquire){
  let atoms=demand.into_values().collect::<Vec<_>>();if !s.knowledge.query_complete(&atoms){let focused=if contextual{(*remaining/2).max(1)}else{*remaining};match s.knowledge.advance_native(focused,memory,&atoms,cancel){Ok(result)=>*remaining=remaining.saturating_sub(result["progress"]["workThisGrant"].as_u64().unwrap_or(0)),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{},Err(e)=>return Err(e)}}
 }
 let mut updates=vec![];let mut pending=active;
 // Every affected independent objective receives a renewable share in
 // the actual grant. Deferred branches retain original time and scope
 // and survive unrelated conversations rather than always revisiting the
 // first changed historical question.
 while !pending.is_empty()&&*remaining>0&&!cancel.load(Ordering::Acquire){
  let before=*remaining;let mut next=vec![];let count=pending.len();
  for (position,index) in pending.into_iter().enumerate(){
   if *remaining==0||cancel.load(Ordering::Acquire){next.push(index);continue;}
   let row=&mut rows[index];let share=(*remaining/(count-position)as u64).max(1);let state=&row["actualOrigin"]["actualCurrentQualifiedMeaningProofState"];let portfolio=&row["actualOrigin"]["actualOriginalQualifiedMeaningPortfolio"];
   let result=super::super::semantic_choice::reassess_qualified_portfolio(s,portfolio,state,grant,share,cancel);let(new_state,used)=match result{Ok(Some(v))=>v,Ok(None)=>{next.push(index);continue;},Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>{next.push(index);continue;},Err(e)=>return Err(e)};*remaining=remaining.saturating_sub(used);
   let complete=new_state["body"]["allNativeQueriesCompleted"]==true;row["actualOrigin"]["actualCurrentQualifiedMeaningProofState"]=new_state.clone();row["actualOrigin"]["actualPendingNativeReassessment"]=json!(!complete);
   let prior=row["actualOrigin"]["actualLastCompletedCommonOutcome"].clone();let now=new_state["body"]["commonVerifiedResult"].clone();
   if complete{
    row["actualOrigin"]["actualLastCompletedCommonOutcome"]=now.clone();row["lastReassessment"]=json!({"source":s.source,"previousInvariantOutcome":prior,"currentInvariantOutcome":now,"ownerMeaningStillUnresolved":true,"actualOriginalQueryTime":row["actualOrigin"]["originalTime"],"actualAllRetainedReadingProofsCurrent":true,"actualSourceProofWorkThisGrant":used});
    if prior!=now{
     let language=if matches!(s.language.as_str(),"en"|"fr"|"de"|"ja"){s.language.as_str()}else{row["originalSourceLanguage"].as_str().unwrap_or("en")};if let Some(text)=historical_change(language,row["originalText"].as_str().unwrap_or(""),&prior,&now){s.responses.push(json!({"text":text,"basis":"exact-retained-competing-intent-reassessment"}));}
     updates.push(json!({"originalSource":row["originalSource"],"originalIntentIdentity":row["identity"],"actualOriginalQueryTime":row["actualOrigin"]["originalTime"],"previousOutcome":prior,"currentOutcome":now,"actualAllOriginallyQualifiedReadingsReassessed":true,"ownerMeaningStillUnresolved":true,"actualNewEvidenceDidNotChooseIntention":true}));
    }
   }else{next.push(index);}
   let mut deps=roots(row);deps.extend(roots(&new_state));row["sourceRoots"]=json!(deps);*row=seal(row.clone())?;
  }
  pending=next;if before==*remaining{break;}
 }
 if !updates.is_empty(){s.answers["competingIntentReassessment"]=json!(updates);}
 if !pending.is_empty(){s.answers["actualDeferredCompetingIntentReassessment"]=json!({"actualOriginalIntentIdentities":pending.iter().map(|i|&rows[*i]["identity"]).collect::<Vec<_>>(),"actualOriginalMeaningAndTimePreserved":true,"actualNotReclassifiedAsFalse":true});}
 Ok(())
}
fn assess_conditions(s:&mut Interaction,rows:&mut [Value],grant:&Value,remaining:&mut u64,cancel:&AtomicBool)->Result<(),String>{
 let affected=changed(s);let mut directly=BTreeSet::new();let mut updates=vec![];
 let upstream=s.answers["semanticTaskContinuityUpdates"].as_array().into_iter().flatten().filter_map(|r|r["taskSource"].as_str()).chain(s.answers["goalAgendaUpdates"].as_array().into_iter().flatten().filter_map(|r|r["goalSource"].as_str())).chain(s.answers["conversationPurposeUpdates"].as_array().into_iter().flatten().filter_map(|r|r["originalQuestionSource"].as_str())).collect::<BTreeSet<_>>();
 for r in rows.iter(){if r["originalSource"].as_str().is_some_and(|id|upstream.contains(id)){directly.insert(r["identity"].as_str().unwrap_or_default().to_owned());}}
 for r in rows.iter_mut(){
  let mut modifications=vec![];let mut conditions=r["conditions"].as_array().cloned().unwrap_or_default();
  for c in &mut conditions{
   let Some(a)=effective_condition(c)else{continue;};if a.validate(true).is_err(){continue;}
   if c["actualStatus"]!="unassessed"&&c["actualReassessmentPending"]!=true&&!super::condition_revalidation::affected(&a,&affected){continue;}
   if *remaining==0||cancel.load(Ordering::Acquire){c["actualReassessmentPending"]=json!(true);continue;}
   let Some(proof)=super::condition_revalidation::evaluate(s,&a,grant,remaining,cancel)?else{c["actualReassessmentPending"]=json!(true);continue;};c["actualReassessmentPending"]=json!(false);let before=c["actualStatus"].clone();let after=proof["status"].clone();
   c["actualStatus"]=after.clone();c["lastObservedProofRoots"]=json!(roots(&proof));c["lastAssessedRevision"]=json!(s.knowledge.revision);
   if before!=after&&before!="unassessed"{modifications.push(json!({"actualComplexScopedConstituentOnly":c["originalSourceEvidence"]["actualConstituentUnderComplexScope"]==true,"atom":c["atom"],"actualQueryAtom":a,"intentConditionKind":c["kind"],"previousActualStatus":before,"currentActualStatus":after,"currentActualProof":proof,"assumptionPromotedToFact":false,"originalConditionModified":false}));}
  }
  r["conditions"]=json!(conditions);if !modifications.is_empty(){directly.insert(r["identity"].as_str().unwrap_or_default().to_owned());r["lastReassessment"]=json!({"source":s.source,"conditionChanges":modifications,"originalObjectiveModified":false});updates.push(json!({"identity":r["identity"],"originalSource":r["originalSource"],"kind":r["kind"],"conditionsChanged":modifications}));}
  *r=seal(r.clone())?;
 }
 let links=graph_links(rows);let mut reached=directly.clone();
 let mut dependents=BTreeMap::<String,BTreeSet<String>>::new();for edge in &links{if edge["reassessmentPropagates"]!=true{continue;}let Some(a)=edge["from"].as_str()else{continue;};let Some(b)=edge["to"].as_str()else{continue;};dependents.entry(b.into()).or_default().insert(a.into());if edge["kind"]=="shared-exact-proposition"{dependents.entry(a.into()).or_default().insert(b.into());}}
 let mut agenda=reached.iter().cloned().collect::<Vec<_>>();while let Some(key)=agenda.pop(){for target in dependents.get(&key).into_iter().flatten(){if reached.insert(target.clone()){agenda.push(target.clone());}}}
 for r in rows.iter_mut(){let Some(id)=r["identity"].as_str()else{continue;};if reached.contains(id)&&!directly.contains(id){r["lastReassessment"]=json!({"source":s.source,"relatedDependencyChanged":true,"originalObjectiveModified":false,"actualExecutionInferred":false});*r=seal(r.clone())?;updates.push(json!({"identity":r["identity"],"originalSource":r["originalSource"],"kind":r["kind"],"relatedDependencyChanged":true}));}}
 if !updates.is_empty(){s.answers["sharedIntentContextUpdates"]=json!(updates);}
 Ok(())
}
fn retain_index(s:&Interaction,records:Vec<Value>,grant:&Value)->(Vec<Value>,Vec<Value>){
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let old=crate::cognition::workspace::serialized_extent(&s.discourse[FIELD]).unwrap_or(0);
 let resident=crate::cognition::workspace::serialized_extent(s).unwrap_or(memory).saturating_mul(4).saturating_sub(old.saturating_mul(4));
 let budget=memory.saturating_sub(resident).saturating_div(8).max(old);let mut used=0u64;let mut kept=vec![];let mut deferred=vec![];
 for row in records{let size=crate::cognition::workspace::serialized_extent(&row).unwrap_or(u64::MAX);
  if row["originalSource"]==s.source||used.saturating_add(size)<=budget{kept.push(row);used=used.saturating_add(size);}else{deferred.push(json!({"identity":row["identity"],"kind":row["kind"],"originalSource":row["originalSource"],"originalTextSha256":row["originalTextSha256"],"sourceRoots":row["sourceRoots"],"actualOriginalIntentIndexDeferredByMemory":true}));}
 }(kept,deferred)
}
pub(super) fn observe(s:&mut Interaction,grant:&Value,budget:u64,cancel:&AtomicBool)->Result<(),String>{
 if !matches!(s.phase.as_str(),"done"|"blocked"|"awaiting-action")||!registered_utterance(&s.source){return Ok(());}
 project_work::observe(s);
 let old=rows(s);let (mut records,deferred)=retain_index(s,rebuild(s,&old)?,grant);let mut remaining=budget;
 reconcile(s,&mut records,grant,&mut remaining,cancel)?;assess_conditions(s,&mut records,grant,&mut remaining,cancel)?;
 records.sort_by_key(|r|(r["originalSource"]!=s.source,if r["kind"]=="task"||r["kind"]=="goal"{0}else if r["kind"]=="competing-interpretations"{1}else{2}));let edges=graph_links(&records);let active=records.iter().filter(|r|r["originalSource"]==s.source||r["identity"]==s.meaning["reviewedIntentIdentity"]).map(|r|&r["identity"]).collect::<Vec<_>>();
 let mut active=active.into_iter().cloned().collect::<Vec<_>>();
 if let Some(id)=s.meaning["selectedIntentIdentity"].as_str(){if records.iter().any(|r|r["identity"]==id)&&!active.iter().any(|v|v==id){active.push(json!(id));}}
 for id in s.meaning["selectedIntentIdentities"].as_array().into_iter().flatten(){if records.iter().any(|r|r["identity"]==*id)&&!active.contains(id){active.push(id.clone());}}
 let mut stack=s.discourse[FIELD]["topicStack"].as_array().cloned().unwrap_or_default();stack.retain(|v|records.iter().any(|r|r["identity"]==v["identity"]));
 for id in &active{stack.retain(|r|r["identity"]!=*id);if let Some(r)=records.iter().find(|r|r["identity"]==*id){stack.insert(0,json!({"identity":id,"originalSource":r["originalSource"],"lastReferenceSource":s.source,"kind":r["kind"],"originalSourceRoots":r["sourceRoots"],"actualSelectedContext":true}));}}

 s.discourse[FIELD]=json!({"schema":SCHEMA,"nodes":records,"edges":edges,"currentSource":s.source,"currentIntentIdentities":active,"topicStack":stack,"actualDeferredIntentIndexReferences":deferred,"originalObjectivesPreserved":true,"assumptionsAreFacts":false,"externalEffectsAuthorized":false});
 if remaining<budget{experience(s,"language.shared-source-intent-context",budget-remaining,Some(true),Value::Null);}Ok(())
}
pub(super) fn source_roots(s:&Interaction)->BTreeSet<String>{let mut r=rows(s).iter().flat_map(roots).collect::<BTreeSet<_>>();r.extend(roots(&s.discourse["pendingSharedIntentReview"]));r.extend(context_resume::roots_pending(s));r.extend(roots(&s.discourse[FIELD]["actualDeferredIntentIndexReferences"]));r.extend(lifecycle::roots(s));r}
pub(super) fn live_intent_lifecycle_blocked(s:&Interaction,kind:&str,id:&str,source:&str,text_sha:Option<&str>)->bool{lifecycle::blocked(s,kind,id,source,text_sha)}
pub(super) fn live_intent_lifecycle_status(s:&Interaction,kind:&str,id:&str,source:&str,text_sha:Option<&str>)->String{lifecycle::status(s,kind,id,source,text_sha)}
pub(super) fn live_inquiry_episode_lifecycle_blocked(s:&Interaction,source:&str,span:&Value,atoms:&Value)->bool{lifecycle::episode_blocked(s,source,span,atoms)}
pub(super) fn surviving_live_lifecycle(s:&Interaction,removed:&BTreeSet<String>)->Value{lifecycle::surviving(s,removed)}
/// Reopen complete original goal components using the same exact native
/// source contract machinery as the contextual target selector. The
/// source-purpose receipt is separate from any conditional condition proof.
fn unresolved_goal_purpose(row:&Value)->Value{json!({"schema":"asterion.control.native-original-goal-purpose-coverage/1","actualOriginalGoalIdentity":row["identity"],"actualOriginalGoalSource":row["originalSource"],"actualOriginalGoalTextSha256":row["originalTextSha256"],"actualOriginalGoalPurposeSourceOrResourceUnresolved":true,"actualCompleteOriginalOwnerGoalPurposeCoverage":false,"actualOriginalGoalPurposeCoverageNotFulfillment":true,"externalEffectsAuthorized":false})}
fn cached_goal_purpose(row:&Value,record:&Value)->Option<Value>{
 let proof=&record["actualOriginalGoalPurposeCoverage"];let mut body=proof.clone();body.as_object_mut()?.remove("digest")?;
 if proof["schema"]!="asterion.control.native-original-goal-purpose-coverage/1"||proof["actualPurposeCoverageMechanismRevision"]!="original-scope-token-gaps/2"||proof["actualOriginalGoalIdentity"]!=row["identity"]||proof["actualOriginalGoalSource"]!=row["originalSource"]||proof["actualOriginalGoalTextSha256"]!=row["originalTextSha256"]||proof["actualOriginalGoalComponentInventoryDigest"]!=digest("control.native-original-owner-goal-component-inventory",&record["goalComponents"]).ok()?||proof["actualOriginalRetainedGoalConstraintProjectionDigest"]!=record["actualOriginalRetainedGoalConstraintProjection"]["digest"]||proof["actualOriginalGoalConstraintScopeUnresolved"]!=(record["actualOriginalGoalConstraintScopeUnresolved"]==true)||proof["digest"]!=digest("control.native-original-owner-goal-purpose-coverage",&body).ok()?{return None;}
 Some(proof.clone())
}
/// A freshly retained agenda record is independently exact-validated by
/// retain_finished before this function. Original source coverage is computed
/// once per changed component inventory and not for every subsequent turn.
pub(super) fn current_native_goal_purpose(s:&Interaction,record:&Value)->Value{
 let text=record["goalComponents"].as_array().into_iter().flatten().filter_map(|v|v["text"].as_str()).collect::<Vec<_>>().join(" + ");let source=record["goalSource"].as_str().unwrap_or("");let roots=record["goalComponents"].as_array().into_iter().flatten().filter_map(|v|v["source"].as_str()).chain(std::iter::once(source)).collect::<BTreeSet<_>>();
 let id=record.get("agendaIdentity").filter(|v|v.is_string()).unwrap_or(&record["agendaIdentitySource"]);let row=json!({"kind":"goal","identity":id,"originalSource":source,"sourceRoots":roots,"originalText":text,"originalTextSha256":asterion_store::persistence::hash(text.as_bytes()),"originalSourceLanguage":record["originalLanguage"],"actualOriginalProjectIdentity":record["actualOriginalProjectIdentity"]});
 let history=source_components::History::new(s);let budget=if s.meaning_memory_grant>0{s.meaning_memory_grant/16}else{4<<20};
 source_components::goal_purpose_coverage(s,&row,record,&history).ok().filter(|v|crate::cognition::workspace::serialized_extent(v).unwrap_or(u64::MAX).saturating_mul(2)<=budget).unwrap_or_else(||unresolved_goal_purpose(&row))
}
pub(super) fn annotate_live_goal_purpose(s:&Interaction,rows:&mut[Value]){
 if rows.is_empty(){return;}let history=source_components::History::new(s);let budget=if s.meaning_memory_grant>0{s.meaning_memory_grant/16}else{4<<20};let mut used=0u64;for row in rows{
  let original=row["originalSource"].as_str().and_then(|source|goal_deliberation::guarded_goal_record(s,source,&row["identity"]));let receipt=original.as_ref().and_then(|r|cached_goal_purpose(row,r).or_else(||source_components::goal_purpose_coverage(s,row,r,&history).ok()));
  if let Some(receipt)=receipt{let extent=crate::cognition::workspace::serialized_extent(&receipt).unwrap_or(u64::MAX).saturating_mul(2);if used.saturating_add(extent)<=budget{used+=extent;row["actualOriginalGoalPurposeCoverage"]=receipt;continue;}}
  row["actualOriginalGoalPurposeCoverage"]=unresolved_goal_purpose(row);
 }
}
pub(super) fn surviving_review(s:&Interaction,removed:&BTreeSet<String>)->Value{let pending=&s.discourse["pendingSharedIntentReview"];if roots(pending).is_disjoint(removed){pending.clone()}else{Value::Null}}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{
 let mut records=rows(s);records.retain(|r|r["originalSource"].as_str().is_some_and(|id|!removed.contains(id))&&(r["kind"]!="document-question"||roots(r).is_disjoint(removed))&&(r["kind"]!="competing-interpretations"||roots(&r["actualOrigin"]["actualOriginalQualifiedMeaningPortfolio"]).is_disjoint(removed)));
 for r in &mut records{if !roots(r).is_disjoint(removed){r["conditions"].as_array_mut().map(|c|c.retain(|v|roots(&v["originalSourceEvidence"]).is_disjoint(removed)));if let Some(c)=r["conditions"].as_array_mut(){for v in c{v["actualStatus"]=json!("unassessed");v["lastObservedProofRoots"]=Value::Null;v["lastAssessedRevision"]=Value::Null;v["qualifiedCanonicalReading"]=Value::Null;v["actualReassessmentPending"]=json!(true);}}r["actualOrigin"]["evaluation"]=Value::Null;if r["kind"]=="competing-interpretations"{r["actualOrigin"]["actualCurrentQualifiedMeaningProofState"]=Value::Null;r["actualOrigin"]["actualPendingNativeReassessment"]=json!(r["actualOrigin"]["actualOriginalQualifiedMeaningPortfolio"].is_object());}r["lastReassessment"]=json!({"sourceWithdrawalRequiresReassessment":true});r["sourceRoots"]=json!(roots(r).difference(removed).cloned().collect::<BTreeSet<_>>());if let Ok(updated)=seal(r.clone()){*r=updated;}}}
 let edges=graph_links(&records);let stack=s.discourse[FIELD]["topicStack"].as_array().into_iter().flatten().filter(|v|roots(v).is_disjoint(removed)&&records.iter().any(|r|r["identity"]==v["identity"])).cloned().collect::<Vec<_>>();let deferred=s.discourse[FIELD]["actualDeferredIntentIndexReferences"].as_array().into_iter().flatten().filter(|r|roots(r).is_disjoint(removed)).cloned().collect::<Vec<_>>();json!({"schema":SCHEMA,"nodes":records,"edges":edges,"topicStack":stack,"actualDeferredIntentIndexReferences":deferred,"originalObjectivesPreserved":true,"externalEffectsAuthorized":false})
}

/// Compact validated original topic candidates for request-local dispatch.
pub(super) fn planning_references(s:&Interaction)->Vec<Value>{
 let active=&s.discourse[FIELD]["currentIntentIdentities"];
 rows(s).into_iter().map(|r|json!({"identity":r["identity"],"kind":r["kind"],"originalSource":r["originalSource"],"entities":r["entities"],"sourceRoots":r["sourceRoots"],"active":active.as_array().is_some_and(|a|a.contains(&r["identity"]))})).collect()
}
/// Resolve a source-intent participant only within the latest explicitly
/// active objective, never from an unrelated old project or by recency
/// alone. The receipt is reference evidence, not proof of its condition.
pub(super) fn active_reference_candidates(s:&Interaction)->BTreeMap<String,Value>{
 let current=&s.discourse[FIELD]["currentIntentIdentities"];let mut proposed=BTreeMap::<String,Vec<Value>>::new();
 for r in rows(s).iter().filter(|r|matches!(r["kind"].as_str(),Some("task"|"goal"|"scenario"|"conditional-goal"))&&current.as_array().into_iter().flatten().any(|id|id==&r["identity"])){
  let Some(source)=r["originalSource"].as_str()else{continue;};for name in r["entities"].as_array().into_iter().flatten().filter_map(Value::as_str){proposed.entry(name.into()).or_default().push(json!({"entity":name,"utteranceSource":source,"intentIdentity":r["identity"],"intentKind":r["kind"],"sourceRoots":r["sourceRoots"],"referenceOnly":true,"conditionNotAnObservation":true,"mentionWitnesses":[],"classWitnesses":[]}));}
 }
 // Equal labels across separate active intents do not establish the
 // intended source referent. Preserve ambiguity rather than first-row
 // selection; ordinary reference alignment can resolve it independently.
 proposed.into_iter().filter_map(|(name,mut rows)|{rows.sort_by_key(|r|json!([r["utteranceSource"],r["intentIdentity"]]).to_string());rows.dedup_by(|a,b|a["utteranceSource"]==b["utteranceSource"]&&a["intentIdentity"]==b["intentIdentity"]);(rows.len()==1).then(||(name,rows.pop().unwrap()))}).collect()
}
fn lexical_review(s:&Interaction,grant:&Value,cancel:&AtomicBool)->Result<Option<(String,Value,Vec<Value>)>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(None);}
 let language=if matches!(s.language.as_str(),"fr"|"de"|"ja"){s.language.clone()}else if s.language=="auto"{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())}else{"en".into()};
 let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory)?};
 let model=if let Some(pack)=pack{&pack.model}else{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(None),Err(e)=>return Err(e)}};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let Some(nodes)=graph["tokens"].as_array()else{return Ok(None);};
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut dictionary=control_language_structure::interlingual_bank::Bank::new(memory/2);
 // These are general discourse review concepts. Actual source morphology
 // and lexical synsets select them; no full request phrase is memorized.
 let mut anchors=BTreeSet::new();for(lemma,pos)in [("progress","n"),("status","n"),("remainder","n"),("completion","n"),("remaining","a"),("remain","v"),("advance","v"),("progress","v"),("reassess","v"),("review","v")]{anchors.extend(english.original_candidates(lemma,pos,cancel)?.into_keys());}
 let mut witnesses=vec![];let mut demonstrative=false;
 for n in nodes{
  let pos=match n["partOfSpeech"].as_str(){Some("VERB")=>"v",Some("NOUN")=>"n",Some("ADJ")=>"a",Some("PRON"|"DET")=>{demonstrative|=n["tag"].as_str().is_some_and(|t|t.contains("PronType=Dem"));continue;},_=>continue};
  let word=n["surface"].as_str().unwrap_or("");let mut forms=BTreeSet::from([word.to_lowercase()]);if let Some(space)=&model.semantic{forms.extend(space.lemmas(word));}
  if let Some(pack)=pack{forms.extend(pack.finite_source_lemmas.get(&word.to_lowercase()).into_iter().flatten().cloned());}
  for form in forms{let senses=if language=="en"{english.original_candidates(&form,pos,cancel)?.into_keys().collect::<BTreeSet<_>>()}else{dictionary.english_senses(&language,&form,Some(match pos{"v"=>"VERB","n"=>"NOUN",_=>"ADJ"}),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect()};
   let common=senses.intersection(&anchors).cloned().collect::<Vec<_>>();if !common.is_empty(){witnesses.push(json!({"sourceLemma":form,"sourceSpan":n["byteSpan"],"sharedOriginalReviewConceptSynsets":common,"sourcePartOfSpeech":n["partOfSpeech"],"sourceLanguage":language}));}
  }
 }
 if witnesses.is_empty(){return Ok(None);}
 // Review intent is read-only and interrogative or an independently observed
 // imperative. Requests to actually modify a project follow native action
 // interpretation, not this status reader.
 let question=s.text.trim_end().ends_with(['?','？']);let imperative=nodes.iter().find(|r|r["head"]==0).is_some_and(|r|r["tag"].as_str().is_some_and(|t|t.contains("Mood=Imp")));
 if !question&&!imperative{return Ok(None);}
 let raw=normalize(&s.text);let mut matches=vec![];
 for r in rows(s).iter().filter(|r|matches!(r["kind"].as_str(),Some("task"|"goal"|"scenario"))){
  let names=r["entities"].as_array().into_iter().flatten().filter_map(Value::as_str).map(normalize).filter(|v|!v.is_empty()).collect::<Vec<_>>();
  let tokens=raw.split_whitespace().collect::<Vec<_>>();
  let exact=names.iter().filter(|name|{let words=name.split_whitespace().collect::<Vec<_>>();!words.is_empty()&&tokens.windows(words.len()).any(|w|w==words.as_slice())}).cloned().collect::<Vec<_>>();
  let label=normalize(r["originalText"].as_str().unwrap_or_default());let exact_label=!label.is_empty()&&raw.contains(&label);
  let explicit_recent=demonstrative&&s.discourse[FIELD]["currentIntentIdentities"].as_array().into_iter().flatten().any(|v|v==&r["identity"]);
  if exact_label||!exact.is_empty()||explicit_recent{matches.push(json!({"record":r,"matchedEntityNames":exact,"matchedOriginalLabel":exact_label,"sourceDeicticReference":explicit_recent}));}
 }
 if matches.is_empty(){return Ok(None);}
 Ok(Some((language,json!({"originalReviewLexicalWitnesses":witnesses,"originalStructure":graph,"sourceObligationContract":control_language_structure::objective::source_contract_from_graph(model,&s.text,&graph,&Value::Null).unwrap_or(Value::Null),"readOnly":true}),matches)))
}
pub(super) fn review(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||s.discourse[FIELD]["nodes"].as_array().is_none_or(|v|v.is_empty())||s.text.len()>1024{return Ok(false);}
 let Some((language,witness,mut candidates))=lexical_review(s,grant,cancel)?else{return Ok(false);};
 // One task and its exact underlying goal may share a source. Merge those
 // source-identical views rather than inventing two distinct owner projects.
 candidates.sort_by_key(|r|(r["record"]["kind"]!="task",r["record"]["identity"].to_string()));candidates.dedup_by(|a,b|a["record"]["originalSource"]==b["record"]["originalSource"]);
 if candidates.len()!=1{
  let choices=candidates.iter().map(|r|json!({"identity":r["record"]["identity"],"originalSource":r["record"]["originalSource"],"originalText":r["record"]["originalText"]})).collect::<Vec<_>>();
  let names=choices.iter().enumerate().map(|(i,r)|format!("{}. {}",i+1,r["originalText"].as_str().unwrap_or(""))).collect::<Vec<_>>().join("\n");
  let intro=match language.as_str(){"fr"=>"Quel objectif voulez-vous examiner ?","de"=>"Welches Ziel möchten Sie überprüfen?","ja"=>"どの目標を確認しますか？",_=>"Which retained objective do you want to review?"};
  s.discourse["pendingSharedIntentReview"]=json!({"source":s.source,"originalText":s.text,"choices":choices,"witness":witness,"language":language});s.meaning=json!({"act":"source-context-review","originalSource":s.source,"ambiguous":true,"sourceIntentWitness":witness});s.answers=json!({"status":"source-context-review-ambiguous","choices":choices,"externalEffectsAuthorized":false});s.responses.push(json!({"text":format!("{intro}\n{names}")}));s.language=language;reject(s,"source-context-review-selection",json!({"choices":choices}));return Ok(true);
 }
 let candidate=candidates.pop().unwrap();finish_review(s,&candidate["record"],witness,&language,grant,cancel)
}
fn finish_review(s:&mut Interaction,record:&Value,witness:Value,language:&str,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 // Conditional guards and desired outcomes have different semantics;
 // ordinary read-only review must use their exact retained native scope.
 if record["kind"]=="conditional-goal"{if !witness["conditional"].is_null(){return Ok(false);}return conditional_goal::resume_source(s,record,&witness,language,grant,cancel);}
 let mut assessments=vec![];let mut remaining=grant["work"].as_u64().unwrap_or(10000);
 for c in record["conditions"].as_array().into_iter().flatten(){
  let Some(a)=effective_condition(c)else{continue;};let proof=super::condition_revalidation::evaluate(s,&a,grant,&mut remaining,cancel)?.unwrap_or(Value::Null);assessments.push(json!({"condition":c,"actualProof":proof,"objectiveConditionNotFact":true}));
 }
 let reviewed_conditions=assessments.iter().map(|r|{let mut cond=r["condition"].clone();cond["lastActualProof"]=r["actualProof"].clone();cond["lastActualStatus"]=r["actualProof"]["status"].clone();cond}).collect::<Vec<_>>();
 let scope=super::task_continuity::scope_dag::evaluate(&record["actualOrigin"]["actualOriginalTaskScopeDag"],&record["originalSource"],&record["originalTextSha256"],&reviewed_conditions,&Value::Null)?;
 let counts=|status:&str|assessments.iter().filter(|r|r["condition"]["originalSourceEvidence"]["actualConstituentUnderComplexScope"]!=true&&r["actualProof"]["status"]==status).count();let yes=counts("supported");let no=counts("refuted");let conflict=counts("inconsistent");let remaining_conditions=assessments.iter().filter(|r|r["condition"]["originalSourceEvidence"]["actualConstituentUnderComplexScope"]!=true).count().saturating_sub(yes+no+conflict);
 let intro=match language{"fr"=>format!("Pour cet objectif, {yes} conditions sont étayées, {no} contredites, {conflict} conflictuelles et {remaining_conditions} non établies."),"de"=>format!("Für dieses Ziel sind {yes} Bedingungen belegt, {no} widerlegt, {conflict} widersprüchlich und {remaining_conditions} ungeklärt."),"ja"=>format!("この目標では、{yes}件の条件に根拠があり、{no}件は反証され、{conflict}件は矛盾し、残り{remaining_conditions}件は未確定です。"),_=>format!("For this objective, {yes} retained conditions are supported, {no} explicitly contradicted, {conflict} conflicting, and {remaining_conditions} not established.")};
 let label=record["originalText"].as_str().unwrap_or("");let mut summary=format!("{label}\n{intro}");
 if let Some(nodes)=scope["actualExpressionAssessments"].as_object(){let mut described=BTreeSet::new();for row in nodes.values(){let description=super::task_continuity::scope_dag::describe_change(language,&json!({"kind":row["kind"],"current":row}));if !description.is_empty()&&described.insert(description.clone()){summary.push(' ' );summary.push_str(&description);}}}
 if assessments.iter().any(|r|r["condition"]["originalSourceEvidence"]["actualConstituentUnderComplexScope"]==true){summary.push_str(match language{"fr"=>" Les éléments des conditions complexes ne comptent pas comme des exigences indépendantes.","de"=>" Die Bestandteile komplexer Bedingungen gelten nicht als unabhängige Anforderungen.","ja"=>" 複合条件の構成要素を独立要件として数えていません。",_=>" Constituents of complex conditions are not counted as separate requirements."});}
 let source_context=record["identity"].as_str().map(|id|crate::cognition::workspace::source_presence_state::contextual_objective_source_evidence(s,id)).unwrap_or(Value::Null);
 if !source_context.is_null(){let disposition=source_context["actualConditionalSourceGoalDisposition"].as_str().unwrap_or("");
  let note=match(language,disposition){
   ("fr","joint-conditional-source-goal-support")=>"Séparément, une même interprétation des sources examinées étaye toutes les conditions natives. La réalisation effective n’est pas établie.",
   ("de","joint-conditional-source-goal-support")=>"Davon getrennt stützt eine gemeinsame Deutung der überprüften Quellen alle nativen Bedingungen. Die tatsächliche Erfüllung ist nicht belegt.",
   ("ja","joint-conditional-source-goal-support")=>"別途、確認済み資料の同一解釈が全条件を支持しています。実際の達成は未確認です。",
   (_,"joint-conditional-source-goal-support")=>"Separately, one coherent interpretation of the reviewed sources supports all of the native goal conditions. Actual completion is not established.",
   ("fr",_)=>"Les sources examinées apportent aussi des éléments conditionnels ; leur interprétation ne vaut pas preuve de réalisation.",
   ("de",_)=>"Die überprüften Quellen liefern auch bedingte Hinweise; ihre Deutung belegt keine Erfüllung.",
   ("ja",_)=>"確認済み資料には条件付きの根拠もありますが、実際の達成を証明するものではありません。",
   _=>"The reviewed source evidence also bears conditionally on this objective. Its interpretation remains separate from verified fulfillment."
  };summary.push(' ');summary.push_str(note);if let Some(change)=crate::cognition::workspace::source_presence_state::goal_evidence_change_description(&source_context,language){summary.push(' ');summary.push_str(&change);}}

 s.meaning=json!({"act":"source-context-review","originalSource":s.source,"reviewedIntentSource":record["originalSource"],"reviewedIntentIdentity":record["identity"],"sourceIntentWitness":witness,"sourceRoots":record["sourceRoots"],"readOnly":true});
 s.answers=json!({"actualConditionalSourceObjectiveEvidence":source_context,"status":"source-context-reviewed","sourceIntent":record,"actualConditionAssessments":assessments,"actualOriginalComposedScopeAssessment":scope,"originalObligationCoverageNotFulfillment":true,"externalEffectsAuthorized":false,"actualExecutionInferred":false});s.responses.push(json!({"text":summary}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;s.language=language.into();let used=grant["work"].as_u64().unwrap_or(10000).saturating_sub(remaining);experience(s,"language.shared-intent-review",used.max(1),Some(true),Value::Null);Ok(true)
}
pub(super) fn choose_review(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let pending=s.discourse["pendingSharedIntentReview"].clone();let Some(original)=pending["source"].as_str().filter(|x|registered_utterance(x))else{return Ok(false);};let Some(choices)=pending["choices"].as_array()else{return Ok(false);};
 let text=s.text.trim();let recent=s.discourse["sourceConversationIntentGraph"].as_array().and_then(|v|v.first()).is_some_and(|r|r["originalSource"]==original);if !recent&&!text.starts_with("option "){return Ok(false);}
 let n=text.strip_prefix("option ").unwrap_or(text).parse::<usize>().ok().and_then(|v|v.checked_sub(1));let names=choices.iter().filter(|r|r["originalText"].as_str().is_some_and(|v|normalize(v)==normalize(text))).collect::<Vec<_>>();let selected=n.and_then(|i|choices.get(i)).or_else(||if let [r]=names.as_slice(){Some(*r)}else{None});let Some(selected)=selected else{return Ok(false);};
 let Some(record)=rows(s).into_iter().find(|r|r["identity"]==selected["identity"]&&r["originalSource"]==selected["originalSource"])else{return Ok(false);};
 let mut witness=pending["witness"].clone();witness["originalReviewSource"]=json!(original);witness["ownerSelectionSource"]=json!(s.source);witness["originalIntentRevalidated"]=json!(true);
 s.discourse.as_object_mut().map(|o|o.remove("pendingSharedIntentReview"));finish_review(s,&record,witness,pending["language"].as_str().unwrap_or("en"),grant,cancel)

}

pub(super) fn annotate_reference(s:&Interaction,meaning:&mut Value){
 if !matches!(meaning["act"].as_str(),Some("query"|"assert"|"count-query"|"alternative-query"))||!focus(s).is_empty(){return;}
 let pronoun=s.text.split(|c:char|!c.is_alphabetic()).any(|w|matches!(w.to_ascii_lowercase().as_str(),"it"|"they"|"this"|"that"|"those"|"them"|"he"|"she"|"him"|"her"));if !pronoun{return;}
 let candidates=active_reference_candidates(s);let mut refs=vec![];let mut source_roots=BTreeSet::new();
 for a in atoms(meaning).unwrap_or_default(){for arg in a.arguments.iter().filter_map(Value::as_str){if let Some(row)=candidates.get(arg){if !refs.contains(row){refs.push(row.clone());}source_roots.extend(roots(row));}}}
 if !refs.is_empty(){meaning["sharedIntentReference"]=json!({"references":refs,"sourceRoots":source_roots,"referenceOnly":true,"goalNotAssertedAsFact":true});}
}
