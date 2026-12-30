//! Open-world scoped quantifier evaluation. Domain, witnesses and contrary
//! witnesses are independently joined over the original variables. A finite
//! observed domain never licenses universal truth or an exact zero count.
//! Universal implications require a source-rule proof for arbitrary fresh
//! binders in an isolated branch; no hypothetical assumption becomes a fact.
use super::*;
use super::super::super::query::{self,Projection};
const SCHEMA:&str="asterion.control.scoped-quantifier-evaluation/1";
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Scope{restriction:Vec<Atom>,conclusion:Atom,binder:String,operator:String,source_operator:String,all_bound_variables:BTreeSet<String>,outer_negative:bool,temporal_scope:Value}
impl Scope{
 fn from(row:&Value)->Result<Self,String>{
  let restriction=decode::<Vec<Atom>>(&row["premises"],"quantifier restriction")?;
  let conclusion=decode::<Atom>(&row["conclusion"],"quantifier conclusion")?;
  if restriction.is_empty()||restriction.iter().any(|a|a.validate(false).is_err()){return Err("E_SCOPE: quantified restriction".into());}
  conclusion.validate(false)?;
  let binder=row["quantifierScope"]["boundVariable"]["var"].as_str().filter(|v|!v.is_empty()).ok_or("E_SCOPE: quantified binder")?.to_owned();
  let variables=restriction.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
  if !variables.contains(&binder)||conclusion.arguments.iter().flat_map(semantic::variables).any(|v|!variables.contains(&v)){return Err("E_SCOPE: unbound quantifier conclusion".into());}
  let operator=match row["quantifier"].as_str(){Some("all"|"every"|"each"|"no"|"conditional-universal")=>"universal",Some("any"|"some")=>"existential",_=>return Err("E_SCOPE: quantifier operator".into())};
  Ok(Self{restriction,conclusion,binder,operator:operator.into(),source_operator:row["quantifier"].as_str().unwrap_or_default().into(),all_bound_variables:variables,outer_negative:row["quantifierScope"]["quantifierOperatorNegated"]==true,temporal_scope:row["temporalScope"].clone()})
 }
 fn conjunction(&self,contrary:bool)->Vec<Atom>{let mut a=self.restriction.clone();a.push(if contrary{self.conclusion.opposite()}else{self.conclusion.clone()});a}
 fn symbolic_target(&self)->Atom{if self.operator=="universal"{self.conclusion.clone()}else{self.conclusion.opposite()}}
}
#[derive(Clone,Debug,Serialize,Deserialize)]
struct Cursor{schema:String,identity:String,index:usize,stage:String,partial:Value,completed:Vec<Value>,pending:Option<Value>,work:u64}
fn identity(knowledge:&ReasonState,readings:&Value,time:Option<i64>)->Result<String,String>{digest("control.scoped-quantifier-input",&json!([knowledge.revision,readings,time]))}
fn known_bindings(answer:&Value,binder:&str)->Vec<Value>{
 let mut rows=BTreeMap::new();for row in answer["solutions"].as_array().into_iter().flatten(){if let Some(value)=row["bindings"].get(binder){rows.entry(value.to_string()).or_insert_with(||value.clone());}}rows.into_values().collect()
}
fn known_assignments(answer:&Value)->usize{
 answer["solutions"].as_array().into_iter().flatten().filter_map(|row|row["bindings"].as_object()).map(|r|json!(r).to_string()).collect::<BTreeSet<_>>().len()
}
fn predicate(a:&Atom)->(String,usize){(a.predicate.clone(),a.arguments.len())}
fn contains_term(v:&Value,value:&str)->bool{
 match v{Value::String(s)=>s==value,Value::Array(a)=>a.iter().any(|v|contains_term(v,value)),Value::Object(o)=>o.values().any(|v|contains_term(v,value)),_=>false}
}
/// Restrict the isolated symbolic proof to backward-reachable predicate
/// dependencies. Omitting irrelevant facts/rules cannot create a proof;
/// inclusion of every reachable actual predicate preserves its constraints.
fn symbolic_request(knowledge:&ReasonState,scope:&Scope,time:Option<i64>,grant:&Value)->Result<Option<Value>,String>{
 if scope.restriction.iter().any(|a|scope.restriction.contains(&a.opposite())){return Ok(None);}
 let mut vars=scope.restriction.iter().flat_map(|a|a.arguments.iter().flat_map(semantic::variables)).collect::<BTreeSet<_>>();
 vars.extend(scope.conclusion.arguments.iter().flat_map(semantic::variables));
 let namespace=digest("control.quantifier-fresh-arbitrary-domain",&json!([knowledge.revision,scope.restriction,scope.conclusion,time]))?;
 let mut bindings=Bindings::new();
 for(i,var)in vars.into_iter().enumerate(){
  let value=format!("scope-arbitrary-{namespace}-{i}");
  if knowledge.bases.iter().map(|f|&f.atom).chain(knowledge.rules.iter().flat_map(|r|r.premises.iter().chain(std::iter::once(&r.conclusion)))).any(|a|a.arguments.iter().any(|v|contains_term(v,&value))){return Err("E_SCOPE: arbitrary binder collides with existing term".into());}
  bindings.insert(var,json!(value));
 }
 let assumptions=scope.restriction.iter().map(|a|semantic::substitute_atom(a,&bindings)).collect::<Result<Vec<_>,_>>()?;
 let target=semantic::substitute_atom(&scope.symbolic_target(),&bindings)?;
 if assumptions.contains(&target){
  return Ok(Some(json!({"trivialRestrictionEntailment":true,"assumptions":assumptions,"target":target,"bindings":bindings})));
 }
 if !knowledge.rules.iter().any(|r|!r.epistemic.conditional()&&semantic::unify_atom(&r.conclusion,&target,&mut Bindings::new()).unwrap_or(false)){return Ok(None);}
 let mut reachable=BTreeSet::from([predicate(&target)]);let mut agenda=std::collections::VecDeque::from([predicate(&target)]);let mut producers=BTreeMap::<(String,usize),Vec<&Rule>>::new();for r in knowledge.rules.iter().filter(|r|!r.epistemic.conditional()){producers.entry(predicate(&r.conclusion)).or_default().push(r);}while let Some(key)=agenda.pop_front(){for r in producers.get(&key).into_iter().flatten(){for p in &r.premises{let key=predicate(p);if reachable.insert(key.clone()){agenda.push_back(key);}}}}
 let facts=knowledge.bases.iter().filter(|f|!f.epistemic.conditional()&&f.valid.contains(time)&&reachable.contains(&predicate(&f.atom))).collect::<Vec<_>>();
 let rules=knowledge.rules.iter().filter(|r|!r.epistemic.conditional()&&reachable.contains(&predicate(&r.conclusion))).collect::<Vec<_>>();let extent=crate::cognition::workspace::serialized_extent(&facts)?.saturating_add(crate::cognition::workspace::serialized_extent(&rules)?).saturating_mul(8);if extent>grant["memoryBytes"].as_u64().unwrap_or(64<<20)/2{return Err(format!("E_RESOURCE: native arbitrary-quantifier source closure requires {} bytes",extent.saturating_mul(2)));}
 Ok(Some(json!({"operation":"cognition.semantic.hypothetical","facts":facts,"rules":rules,"assumptions":assumptions,"query":[target],"time":time,"sourceRoot":format!("arbitrary-quantifier-proof:{namespace}"),"grant":grant,"arbitraryBindings":bindings})))
}
fn symbolic_supported(branch:&Value)->bool{
 branch["trivialRestrictionEntailment"]==true||
 (branch["complete"]==true&&branch["baseModified"]==false&&branch["alternative"]["closureComplete"]==true&&
 branch["alternative"]["conditionalSolutions"].as_array().is_some_and(|v|!v.is_empty()&&v.iter().all(|r|r["contraryEvidence"].as_array().is_none_or(Vec::is_empty)))&&
 branch["alternative"]["conjuncts"].as_array().is_some_and(|rows|rows.iter().all(|r|r["negative"].as_array().is_none_or(Vec::is_empty))))
}
/// The same admitted quantified scope and evidence-to-truth projection can
/// be used for actual native beliefs or explicitly conditional source worlds.
/// A source-world caller supplies no arbitrary-binder proof merely because
/// its observed domain is finite or all observed members agree.
pub(super) fn normalized_source_scope(row:&Value)->Result<Value,String>{let scope=Scope::from(row)?;Ok(json!({"restriction":scope.restriction,"conclusion":scope.conclusion,"boundVariable":scope.binder,"operator":scope.operator,"sourceOperator":scope.source_operator,"allBoundVariables":scope.all_bound_variables,"outerNegation":scope.outer_negative,"temporalScope":scope.temporal_scope}))}
pub(super) fn quantified_support_status(operator:&str,outer_negative:bool,arbitrary_binder_proof:bool,has_affirmative:bool,has_contrary:bool,conflict:bool)->Option<&'static str>{
 let (positive,negative)=match operator{"universal"=>(arbitrary_binder_proof,has_contrary),"existential"=>(has_affirmative,arbitrary_binder_proof),_=>return None};
 Some(if conflict||positive&&negative{"inconsistent"}else{match(positive,negative,outer_negative){(true,false,false)|(false,true,true)=>"supported",(false,true,false)|(true,false,true)=>"refuted",_=>"unknown"}})
}
fn result(scope:&Scope,partial:&Value)->Value{
 let domain=known_bindings(&partial["domain"],&scope.binder);
 let witnesses=known_bindings(&partial["affirmative"],&scope.binder);let contrary=known_bindings(&partial["contrary"],&scope.binder);
 let proof=symbolic_supported(&partial["symbolic"]);
 let conflict=[&partial["domain"],&partial["affirmative"],&partial["contrary"]].iter().any(|r|r["status"]=="inconsistent");
 let status=quantified_support_status(&scope.operator,scope.outer_negative,proof,!witnesses.is_empty(),!contrary.is_empty(),conflict).unwrap_or("unknown");
 json!({"status":status,"operator":scope.operator,"sourceOperator":scope.source_operator,"allBoundVariables":scope.all_bound_variables,"knownDomainAssignments":known_assignments(&partial["domain"]),"knownAffirmativeAssignments":known_assignments(&partial["affirmative"]),"knownContraryAssignments":known_assignments(&partial["contrary"]),"outerNegation":scope.outer_negative,"restriction":scope.restriction,"conclusion":scope.conclusion,"boundVariable":scope.binder,"temporalScope":scope.temporal_scope,"causalIdentificationEstablished":false,"knownDomainMembers":domain,"knownAffirmativeMembers":witnesses,"knownContraryMembers":contrary,"domainProof":partial["domain"],"affirmativeProof":partial["affirmative"],"contraryProof":partial["contrary"],"symbolicEntailment":partial["symbolic"],"symbolicEntailmentEstablished":proof,"universeExhaustivenessEstablished":false,"absenceIsFalse":false,"knownDomainIsNotUniversalProof":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false})
}
pub(super) fn execute(knowledge:&ReasonState,readings:&Value,time:Option<i64>,checkpoint:Option<&Value>,grant:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let rows=readings.as_array().filter(|v|!v.is_empty()).ok_or("E_SCOPE: independent quantified readings")?;let scopes=rows.iter().map(Scope::from).collect::<Result<Vec<_>,_>>()?;let demands=scopes.iter().flat_map(|scope|scope.restriction.iter().cloned().chain(std::iter::once(scope.conclusion.clone()))).collect::<Vec<_>>();if !knowledge.query_complete(&demands){return Err("E_SCOPE: complete verified quantified dependency closure required".into());}let id=identity(knowledge,readings,time)?;
 let mut cursor=if let Some(cp)=checkpoint{let c=decode::<Cursor>(cp,"quantifier continuation")?;
  if c.schema!=SCHEMA||c.identity!=id||c.index>scopes.len()||c.completed.len()!=c.index||!matches!(c.stage.as_str(),"domain"|"affirmative"|"contrary"|"symbolic"|"complete"){return Err("E_CONTINUATION: quantified scope identity".into());}c
 }else{Cursor{schema:SCHEMA.into(),identity:id,index:0,stage:"domain".into(),partial:json!({}),completed:vec![],pending:None,work:0}};
 let limit=grant["work"].as_u64().unwrap_or(10000);let start=cursor.work;let mut blocker=Value::Null;
 while cursor.stage!="complete"&&cursor.work-start<limit{
  if cancel.load(Ordering::Acquire){blocker=json!({"kind":"interrupted"});break;}
  let scope=scopes.get(cursor.index).ok_or("E_CONTINUATION: quantified reading cursor")?;
  if scope.temporal_scope["past"]==true&&time.is_none(){
   cursor.completed.push(json!({"status":"unknown","operator":scope.operator,"outerNegation":scope.outer_negative,"restriction":scope.restriction,"conclusion":scope.conclusion,"boundVariable":scope.binder,"knownDomainMembers":[],"knownAffirmativeMembers":[],"knownContraryMembers":[],"symbolicEntailmentEstablished":false,"temporalScope":scope.temporal_scope,"temporalScopeUnresolved":true,"absenceIsFalse":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false}));
   cursor.index+=1;cursor.partial=json!({});cursor.pending=None;cursor.work+=1;cursor.stage=if cursor.index==scopes.len(){"complete"}else{"domain"}.into();continue;
  }
  let remaining=limit-(cursor.work-start);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
  let resident=crate::cognition::workspace::serialized_extent(&cursor)?.saturating_mul(2);let available=memory.saturating_sub(resident);
  if available==0{blocker=json!({"kind":"memory","minimumMemoryBytes":resident.saturating_add(1)});break;}
  let local=json!({"work":remaining,"memoryBytes":available});
  if cursor.stage=="symbolic"{
   let branch=if let Some(cp)=&cursor.pending{semantic::execute_cancelable(&json!({"operation":"cognition.semantic.hypothetical","checkpoint":cp,"grant":local}),cancel)?}
    else if let Some(request)=match symbolic_request(knowledge,scope,time,&local){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>{blocker=json!({"kind":"memory","detail":e,"actualOriginalSymbolicQuantifierScopeRetained":true});break;},Err(e)=>return Err(e)}{
     if request["trivialRestrictionEntailment"]==true{json!({"complete":true,"trivialRestrictionEntailment":true,"assumptions":request["assumptions"],"target":request["target"],"freshArbitraryBindings":request["bindings"],"worldFactsAsserted":false})}
     else{semantic::execute_cancelable(&request,cancel)?}
    }else{json!({"complete":true,"symbolicEntailmentEstablished":false,"reason":"no independent source rule route or contradictory restriction","worldFactsAsserted":false})};
   let used=branch["progress"]["workThisGrant"].as_u64().unwrap_or(0);cursor.work+=if branch["complete"]==true{used.max(1)}else{used};
   if branch["complete"]!=true{if branch["state"]=="blocked"{return Ok(json!({"complete":false,"state":"blocked","blocker":branch["blocker"],"progress":{"workThisGrant":cursor.work-start}}));}
    cursor.pending=Some(branch["checkpoint"].clone());blocker=branch["blocker"].clone();break;}
   let mut proof=branch;proof.as_object_mut().map(|m|m.remove("checkpoint"));cursor.partial["symbolic"]=proof;
   cursor.completed.push(result(scope,&cursor.partial));cursor.index+=1;cursor.partial=json!({});cursor.pending=None;cursor.stage=if cursor.index==scopes.len(){"complete"}else{"domain"}.into();continue;
  }
  let queries=match cursor.stage.as_str(){"domain"=>scope.restriction.clone(),"affirmative"=>scope.conjunction(false),"contrary"=>scope.conjunction(true),_=>return Err("E_SCOPE: unknown evaluation stage".into())};
  let r=query::execute(knowledge,&queries,time,cursor.pending.as_ref(),&local,Projection::Bindings,None,cancel)?;
  let used=r["progress"]["workThisGrant"].as_u64().unwrap_or(0);cursor.work+=if r["complete"]==true{used.max(1)}else{used};
  if r["complete"]!=true{cursor.pending=Some(r["checkpoint"].clone());blocker=r["blocker"].clone();break;}
  cursor.partial[&cursor.stage]=r["answer"].clone();cursor.pending=None;cursor.stage=match cursor.stage.as_str(){"domain"=>"affirmative","affirmative"=>"contrary",_=>"symbolic"}.into();
 }
 let complete=cursor.stage=="complete";let statuses=cursor.completed.iter().filter_map(|r|r["status"].as_str()).collect::<BTreeSet<_>>();
 let invariant=complete&&statuses.len()==1;let status=if invariant{statuses.first().copied().unwrap_or("unknown")}else{"ambiguous"};
 Ok(json!({"complete":complete,"state":if complete{"evaluated"}else{"suspended"},"status":status,"readings":cursor.completed,"allOriginalReadingsEvaluated":complete,"conclusionInvariantAcrossReadings":invariant,"absenceIsFalse":false,"worldFactsAsserted":false,"externalEffectsAuthorized":false,"checkpoint":cursor,"blocker":blocker,"progress":{"workThisGrant":cursor.work-start}}))
}
pub(super) fn finish(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let canonical=super::super::super::meaning_context::accepted_quantifier_readings(s)?.unwrap_or_else(||s.meaning["readings"].clone());
 let contextual=s.pending.as_ref().is_some_and(|p|p["schema"]=="asterion.control.ordinary-native-contextual-quantifiers/1")||s.pending.is_none()&&super::super::super::dialogue::quantified_role_context_relevant(s,&canonical);
 let r=if contextual{super::super::super::dialogue::evaluate_contextual_quantifier_readings(s,&canonical,s.pending.as_ref(),grant,cancel)?}else{execute(&s.knowledge,&canonical,s.time,s.pending.as_ref(),grant,cancel)?};
 experience(s,"semantic.scoped-native-quantifier",r["progress"]["workThisGrant"].as_u64().unwrap_or(0),(r["complete"]==true).then_some(true),Value::Null);
 if r["complete"]!=true{
  if r["state"]=="blocked"{reject(s,"scoped-quantifier-proof",r["blocker"].clone());}
  else{s.pending=Some(r["checkpoint"].clone());s.blocker=r["blocker"].clone();}return Ok(());
 }
 let mut remaining=grant["work"].as_u64().unwrap_or(0).saturating_sub(r["progress"]["workThisGrant"].as_u64().unwrap_or(0)).min(8192);let before=remaining;
 let mut answer=r;answer.as_object_mut().map(|m|m.remove("checkpoint"));answer["closureComplete"]=json!(true);
 let status=answer["status"].as_str().unwrap_or("unknown").to_owned();
 let mut text=match status.as_str(){"supported"=>"Yes, that scoped conclusion is established by the current source evidence.","refuted"=>"No, the current evidence establishes the contrary scoped conclusion.","inconsistent"=>"The evidence is inconsistent within that scope; I cannot establish a single consistent answer.","ambiguous"=>"The original sentence has competing scope readings with different outcomes. I have not selected one by assuming the answer.",_=>"I cannot establish that quantified conclusion from the available evidence."}.to_owned();
 for row in answer["readings"].as_array().into_iter().flatten().take(4){
  if row["temporalScopeUnresolved"]==true{text.push_str(" The question refers to a past time, but no exact relevant observation time is established; I have not substituted present facts.");continue;}
  let n=row["knownDomainMembers"].as_array().map(Vec::len).unwrap_or(0);let yes=row["knownAffirmativeMembers"].as_array().map(Vec::len).unwrap_or(0);let no=row["knownContraryMembers"].as_array().map(Vec::len).unwrap_or(0);
  if row["sourceOperator"]=="conditional-universal"&&row["allBoundVariables"].as_array().is_some_and(|v|v.len()>1){
   text.push_str(&format!(" Known joined assignments meeting the restrictions: {}; affirmative assignments: {}; explicit contrary assignments: {}.",row["knownDomainAssignments"].as_u64().unwrap_or(0),row["knownAffirmativeAssignments"].as_u64().unwrap_or(0),row["knownContraryAssignments"].as_u64().unwrap_or(0)));
  }else{text.push_str(&format!(" Known members meeting the restrictions: {n}; affirmative witnesses: {yes}; explicit contrary witnesses: {no}."));}
  if row["symbolicEntailmentEstablished"]==true{text.push_str(" A source-rule proof also establishes the conditional conclusion for an arbitrary member of the restricted class.");}
  else{text.push_str(" The known members are not an exhaustive universe, and missing evidence is not false.");}
 }
 if let Some(attributed)=dialogue::existential_quantified_context(s,&answer,grant,&mut remaining,cancel)?{
  let status=attributed["sameAttributedConclusionAcrossOriginalReadings"].as_str().unwrap_or("unknown");let summary=match status{"source-attributed-refutation"=>"An earlier reported anonymous existence supplies a counterexample to the requested universal scope, if that report is accepted.","source-attributed-support"=>"An earlier reported anonymous existence supports the requested scope, if that report is accepted.",_=>"Earlier attributed existential descriptions provide conditional evidence for some of the competing scopes."};
  text.push_str(&format!(" {summary} No named witness or exhaustive count has been inferred."));answer["sourceAttributedExistentialConsequence"]=attributed;
 }
 if before>remaining{experience(s,"semantic.source-existential-consequence",before-remaining,None,Value::Null);}
 if let Some(original)=s.meaning["purposeExplanation"]["originalText"].as_str(){
  text=format!("For your earlier question, “{original}”: {text}");
  answer["quantifiedExplanation"]=json!({"originalQuestion":s.meaning["purposeExplanation"],"originalScopeReplayed":true,"worldFactsAsserted":false,"externalEffectsAuthorized":false});
 }
 if matches!(s.language.as_str(),"fr"|"de"){
  // Localized realization uses the same evaluated scope status and exact
  // witness counts, with every alternative and uncertainty preserved.
  let fr=s.language=="fr";
  text=match(fr,status.as_str()){
   (true,"supported")=>"Oui, les preuves actuelles établissent la conclusion dans cette portée.",
   (true,"refuted")=>"Non, les preuves actuelles établissent la conclusion contraire.",
   (true,"inconsistent")=>"Les preuves sont contradictoires dans cette portée.",
   (true,"ambiguous")=>"Les interprétations de portée donnent des résultats différents.",
   (true,_)=>"Les éléments disponibles ne suffisent pas à établir cette conclusion quantifiée.",
   (false,"supported")=>"Ja, die aktuellen Belege bestätigen die Schlussfolgerung in diesem Geltungsbereich.",
   (false,"refuted")=>"Nein, die aktuellen Belege bestätigen die gegenteilige Schlussfolgerung.",
   (false,"inconsistent")=>"Die Belege in diesem Geltungsbereich sind widersprüchlich.",
   (false,"ambiguous")=>"Die verschiedenen Geltungsbereiche ergeben unterschiedliche Ergebnisse.",
   _=>"Die vorhandenen Belege reichen für diese quantifizierte Schlussfolgerung nicht aus."
  }.to_owned();
  for row in answer["readings"].as_array().into_iter().flatten().take(4){
   if row["temporalScopeUnresolved"]==true{text.push_str(if fr{" La date pertinente n’est pas établie ; je n’ai pas substitué les faits actuels."}else{" Der relevante Zeitpunkt ist nicht belegt; aktuelle Tatsachen wurden nicht eingesetzt."});continue;}
   let n=row["knownDomainMembers"].as_array().map(Vec::len).unwrap_or(0);let yes=row["knownAffirmativeMembers"].as_array().map(Vec::len).unwrap_or(0);let no=row["knownContraryMembers"].as_array().map(Vec::len).unwrap_or(0);
   text.push_str(&if fr{format!(" Membres connus répondant aux restrictions : {n} ; témoins affirmatifs : {yes} ; témoins contraires : {no}.")}else{format!(" Bekannte Mitglieder im Geltungsbereich: {n}; bestätigende Beispiele: {yes}; Gegenbeispiele: {no}.")});
   text.push_str(if row["symbolicEntailmentEstablished"]==true{if fr{" Une règle source établit également la conclusion pour un membre arbitraire de la classe restreinte."}else{" Eine Quellenregel belegt außerdem die Schlussfolgerung für ein beliebiges Mitglied der eingeschränkten Klasse."}}else if fr{" Les membres connus ne constituent pas une population exhaustive."}else{" Die bekannten Mitglieder bilden keine vollständige Population."});
  }
  if answer["sourceAttributedExistentialConsequence"].is_object(){text.push_str(if fr{" Une description existentielle antérieure fournit aussi des éléments conditionnels, sans témoin nommé."}else{" Eine frühere Existenzaussage liefert zudem bedingte Belege, ohne benannten Zeugen."});}
  if let Some(original)=s.meaning["purposeExplanation"]["originalText"].as_str(){text=if fr{format!("Pour votre question précédente « {original} » : {text}")}else{format!("Zu deiner früheren Frage „{original}“: {text}")};}
 }
 s.answers=answer;s.responses.push(json!({"text":text,"basis":"scoped-quantifier-proof"}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;Ok(())
}
