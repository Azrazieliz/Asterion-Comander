//! Natural-language provisional worlds over the existing independently
//! verified hypothetical branch engine. Original clauses are parsed, exact
//! replacement roles are established from the factual evidence, and later
//! scenario questions reopen the same assumptions without changing facts.
use super::*;
const SCHEMA:&str="asterion.control.conversational-scenario/1";
fn reading(s:&Interaction,text:&str,query:bool,memory:u64,cancel:&AtomicBool)->Result<Option<(Vec<Atom>,Value)>,String>{
 if let Ok(meaning)=compose(s,text,0){
  if meaning["act"]==(if query{"query"}else{"assert"})&&meaning.get("supersedesFact").is_none(){
   if let Ok(rows)=atoms(&meaning){if rows.iter().all(|a|a.validate(!query).is_ok()){return Ok(Some((rows,json!({"basis":"native grammatical composition","meaning":meaning}))));}}
  }
 }
 let known=json!(s.knowledge);
 let reading=document_open_reading(text,&s.source,&s.model,Some(&known),query,memory,cancel)?;
 let Some(row)=reading else{return Ok(None);};
 let rows=atoms(&row["meaning"])?;if rows.iter().any(|a|a.validate(!query).is_err()){return Ok(None);}
 Ok(Some((rows,json!({"basis":"native source dependency and lexical graph","receipt":row}))))
}
fn exact_replacement(s:&Interaction,new:&[Atom],old:&str)->Option<(Vec<Atom>,Value)>{
 let [assumption]=new else{return None;};
 let old=open_frame_term(s,old,0,true).ok()?;if !old.is_string(){return None;}
 let mut candidates=vec![];
 for (slot,term) in assumption.arguments.iter().enumerate(){
  if !term.is_string()||term==&old{continue;}
  let mut prior=assumption.clone();prior.arguments[slot]=old.clone();
  let witnesses=s.knowledge.bases.iter().filter(|f|f.atom==prior&&f.valid.contains(s.time)&&!f.epistemic.conditional()).map(|f|json!({"fact":f.id,"sources":f.sources,"atom":f.atom})).collect::<Vec<_>>();
  if !witnesses.is_empty(){candidates.push((prior,json!({"changedRole":slot,"oldTerm":old,"newTerm":term,"factualWitnesses":witnesses})));}
 }
 let [(prior,evidence)]=candidates.as_slice()else{return None;};Some((vec![prior.clone()],evidence.clone()))
}
fn implicit_replacement(s:&Interaction,new:&[Atom],surface:&str)->Option<(Vec<Atom>,Value)>{
 let [assumption]=new else{return None;};let lower=surface.trim().to_lowercase();
 let roles=assumption.arguments.iter().enumerate().filter_map(|(slot,v)|{let name=v.as_str()?;let prefix=lower.strip_suffix(name)?;if prefix.chars().last().is_some_and(char::is_whitespace){Some(slot)}else{None}}).collect::<Vec<_>>();
 let [changed_role]=roles.as_slice()else{return None;};
 let mut candidates=BTreeMap::<String,(Atom,usize,Vec<Value>)>::new();
 for f in s.knowledge.bases.iter().filter(|f|f.atom.predicate==assumption.predicate&&f.atom.negative==assumption.negative&&f.atom.arguments.len()==assumption.arguments.len()&&f.valid.contains(s.time)&&!f.epistemic.conditional()){
  let differences=f.atom.arguments.iter().zip(&assumption.arguments).enumerate().filter(|(_, (a,b))|a!=b).map(|(slot,_)|slot).collect::<Vec<_>>();
  let [slot]=differences.as_slice()else{continue;};if slot!=changed_role{continue;}
  if !f.atom.arguments[*slot].is_string()||!assumption.arguments[*slot].is_string(){continue;}
  candidates.entry(f.atom.key()).or_insert_with(||(f.atom.clone(),*slot,vec![])).2.push(json!({"fact":f.id,"sources":f.sources,"atom":f.atom}));
 }
 if candidates.len()!=1{return None;}let (_, (prior,slot,witnesses))=candidates.into_iter().next()?;
 Some((vec![prior.clone()],json!({"changedRole":slot,"oldTerm":prior.arguments[slot],"newTerm":assumption.arguments[slot],"factualWitnesses":witnesses,"implicitContrastUniquelyGrounded":true,"contrastAlignedToTrailingSourceRole":true})))
}
fn live_retractions(s:&Interaction,rows:&[Atom])->bool{
 rows.iter().all(|a|s.knowledge.bases.iter().any(|f|f.atom==*a&&f.valid.contains(s.time)&&!f.epistemic.conditional()))
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!matches!(s.language.as_str(),"en"|"auto")||!s.text.trim_end().ends_with('?'){return Ok(false);}
 let source=s.text.trim();let source_offset=s.text.len()-s.text.trim_start().len();let lower=source.to_ascii_lowercase();let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);
 let carried=lower.starts_with("what if ");
 let follow=["under that assumption, ","in that scenario, ","under those assumptions, ","in that hypothetical, "].into_iter().find(|p|lower.starts_with(p));
 let (assumptions,retract,query,evidence,scenario_source)=if let Some(prefix)=follow{
  let prior=&s.discourse["lastHypothetical"];
  if prior["schema"]!=SCHEMA||prior["scenarioSource"].as_str().is_none_or(|v|!registered_utterance(v)){return Ok(false);}
  let assumptions=decode::<Vec<Atom>>(&prior["assumptions"],"prior hypothetical assumptions")?;
  let retract=decode::<Vec<Atom>>(&prior["retract"],"prior hypothetical exact exclusions")?;
  let witness_ids=prior["originalAssumptionEvidence"]["exactReplacementEvidence"]["factualWitnesses"].as_array().into_iter().flatten().filter_map(|v|v["fact"].as_str()).collect::<BTreeSet<_>>();
  if !live_retractions(s,&retract)||(!retract.is_empty()&&!s.knowledge.bases.iter().any(|f|witness_ids.contains(f.id.as_str())&&f.valid.contains(s.time))){reject(s,"scenario-source-changed",json!({"detail":"The factual relationship that defined the earlier replacement no longer exists. Restate the hypothetical to continue.","priorScenarioSource":prior["scenarioSource"]}));return Ok(true);}
  let query=source[prefix.len()..].trim();
  if query.is_empty(){return Ok(false);}
  (assumptions,retract,query,json!({"reopenedScenarioSource":prior["scenarioSource"],"originalAssumptionEvidence":prior["originalAssumptionEvidence"],"currentQuerySpan":[source_offset+source.len()-query.len(),source_offset+source.len()],"currentBaseRevision":s.knowledge.revision}),prior["scenarioSource"].clone())
 }else{
  let prefix=["suppose ","imagine ","if ","what if "].into_iter().find(|p|lower.starts_with(p));
  let Some(prefix)=prefix else{return Ok(false);};
  let tail=&source[prefix.len()..];
  let (raw_premise,mut query)=if carried{
   let Some(premise)=tail.strip_suffix('?')else{return Ok(false);};(premise,"")
  }else{
   let Some(boundary)=tail.find(['.',';',','])else{return Ok(false);};(&tail[..boundary],tail[boundary+1..].trim())
  };
  let premise_start=source_offset+prefix.len()+raw_premise.len()-raw_premise.trim_start().len();let premise=raw_premise.trim();
  if query.to_ascii_lowercase().starts_with("then "){query=query[5..].trim();}
  if premise.is_empty()||(!carried&&(query.is_empty()||!query.ends_with('?'))){return Ok(false);}
  let lower_premise=premise.to_ascii_lowercase();
  let implicit=lower_premise.ends_with(" instead");
  let (new,old)=if let Some(i)=lower_premise.find(" instead of "){(&premise[..i],Some(premise[i+12..].trim()))}
   else if implicit{(&premise[..premise.len()-8],None)}else{(premise,None)};
  let new=new.trim();let Some((assumptions,premise_evidence))=reading(s,new,false,memory,cancel)?else{return Ok(false);};
  if assumptions.is_empty(){return Ok(false);}
  let (retract,changed)=if let Some(old)=old{
   let Some((retract,changed))=exact_replacement(s,&assumptions,old)else{
    reject(s,"scenario-replacement-ambiguity",json!({"detail":"I could not establish one exact factual relationship to replace under this assumption.","oldMention":old,"newAssumption":assumptions}));return Ok(true);
   };(retract,changed)
  }else if implicit{let Some((retract,changed))=implicit_replacement(s,&assumptions,new)else{
    reject(s,"scenario-replacement-ambiguity",json!({"detail":"The word 'instead' did not uniquely establish the factual relationship to replace. Name the original relationship explicitly.","newAssumption":assumptions}));return Ok(true);
   };(retract,changed)}else{(vec![],Value::Null)};
  (assumptions,retract,query,json!({"originalAssumptionSpan":[premise_start,premise_start+new.len()],"querySpan":if carried{Value::Null}else{json!([source_offset+source.len()-query.len(),source_offset+source.len()])},"oldMentionSpan":old.and_then(|v|{let at=premise_start+premise.rfind(v)?;Some(json!([at,at+v.len()]))}),"assumptionSourceEvidence":premise_evidence,"exactReplacementEvidence":changed,"currentBaseRevision":s.knowledge.revision}),json!(s.source))
 };
 let mut extra_purposes=vec![];let mut primary_excluded=Value::Null;let mut purpose_coverage=Value::Null;
 let (queries,query_evidence)=if carried{
  purpose_coverage=super::discourse_purpose::hypothetical_purpose_plan(s,&assumptions,&retract);let purposes=purpose_coverage["actualAffectedOriginalReadOnlyPurposes"].as_array().cloned().unwrap_or_default();
  if let Some(primary)=purposes.first(){let rows=decode::<Vec<Atom>>(&primary["query"],"earlier original conversational purpose")?;primary_excluded=primary["excludedBinding"].clone();extra_purposes=purposes.iter().skip(1).cloned().collect();
   (rows,json!({"basis":"source-purpose-graph affected earlier read-only questions","priorQuerySource":primary["originalSource"],"priorQuestionText":primary["originalText"],"priorQueryAtoms":primary["query"],"queryIdentity":primary["queryIdentity"],"separateAffectedPurposeCount":purposes.len(),"notAssumingMostRecentTopic":true}))
  }else{if purpose_coverage["actualDeferredOriginalPurposeScopes"].as_array().is_some_and(|v|!v.is_empty()){reject(s,"scenario-original-purpose-scope-deferred",json!({"actualAffectedOriginalPurposeScopes":purpose_coverage["actualDeferredOriginalPurposeScopes"],"actualOriginalAssumptionsPreserved":assumptions,"actualNoUnrelatedPriorQuestionSubstituted":true,"externalEffectsAuthorized":false}));return Ok(true);}let prior=&s.discourse["meaning"];let prior_source=s.discourse["source"].as_str().filter(|v|registered_utterance(v));
   if s.discourse["independentFocus"]!=true||prior["act"]!="query"||prior_source.is_none(){reject(s,"scenario-query-focus",json!({"detail":"No independently established prior question is available. State what you want to examine in this hypothetical."}));return Ok(true);}primary_excluded=prior["excludedBinding"].clone();
   (atoms(prior)?,json!({"basis":"exact prior query graph retained","priorQuerySource":prior_source,"priorQueryAtoms":prior["atoms"]}))}
 }else{
  let Some(rows)=reading(s,query,true,memory,cancel)?else{return Ok(false);};primary_excluded=rows.1["meaning"]["excludedBinding"].clone();rows
 };
 if queries.is_empty()||assumptions.is_empty(){return Ok(false);}
 for a in assumptions.iter().chain(&retract){a.validate(true)?;}
 let mut evidence=evidence;evidence["querySourceEvidence"]=query_evidence;
 s.meaning=json!({"act":"counterfactual-query","atoms":queries,"assumptions":assumptions,"retract":retract,"replaceOpposites":true,"composition":SCHEMA,"scenarioSource":scenario_source,"scenarioSourceEvidence":evidence,"factualContextUnmodified":true,"externalEffectsAuthorized":false});
 if !primary_excluded.is_null(){s.meaning["queryExcluded"]=primary_excluded;}
 if !extra_purposes.is_empty(){s.meaning["conversationPurposes"]=json!(extra_purposes);}if purpose_coverage.is_object(){purpose_coverage.as_object_mut().map(|r|r.remove("actualAffectedOriginalReadOnlyPurposes"));s.meaning["actualHypotheticalDependencyCoverage"]=purpose_coverage;}
 s.interpretations=json!([{"meaning":s.meaning,"originalUtteranceSource":s.source,"sourceScopePreserved":true,"externalEffectsAuthorized":false}]);
 s.pending=None;s.phase="interpret".into();s.blocker=Value::Null;s.language="en".into();experience(s,"language.hypothetical-scenario-composition",1,Some(true),Value::Null);Ok(true)
}
fn branch_names(s:&Interaction,answer:&Value)->Vec<String>{
 let mut names=BTreeSet::new();
 for field in ["solutions","conditionalSolutions"]{for row in answer[field].as_array().into_iter().flatten(){
  for value in row["bindings"].as_object().into_iter().flat_map(|m|m.values()){
   if let Some(name)=value.as_str(){names.insert(scoped_subject_label(s,name));}
   else{names.insert(value.to_string());}
  }
 }}names.into_iter().collect()
}
fn describe(s:&Interaction,branch:&Value)->String{
 let names=branch_names(s,branch);if !names.is_empty(){return names.join(", ");}
 let status=branch["status"].as_str().unwrap_or("unknown");match(s.language.as_str(),status){
  ("fr","supported"|"conditional")=>"la relation est étayée",("fr","refuted")=>"la relation est explicitement contredite",("fr","inconsistent")=>"les éléments se contredisent",("fr",_)=>"aucune relation correspondante n’est établie",
  ("de","supported"|"conditional")=>"die Beziehung ist belegt",("de","refuted")=>"die Beziehung ist ausdrücklich widerlegt",("de","inconsistent")=>"die Belege widersprechen sich",("de",_)=>"keine entsprechende Beziehung ist belegt",
  ("ja","supported"|"conditional")=>"関係が支持されています",("ja","refuted")=>"関係が明確に反証されています",("ja","inconsistent")=>"証拠が矛盾しています",("ja",_)=>"該当する関係は確定していません",
  (_,"supported"|"conditional")=>"the relationship is supported",(_,"refuted")=>"the relationship is explicitly refuted",(_,"inconsistent")=>"the evidence conflicts",_=>"no matching relationship is established"
 }.into()
}
fn branch_text(s:&Interaction,original:Option<&str>,factual:&Value,alternative:&Value)->String{
 let (a,b)=(describe(s,factual),describe(s,alternative));match(s.language.as_str(),original){
  ("fr",Some(q))=>format!("Pour votre question « {q} », contexte factuel : {a}. Sous la même hypothèse : {b}."),
  ("fr",None)=>format!("Dans le contexte factuel : {a}. Sous l’hypothèse indiquée : {b}."),
  ("de",Some(q))=>format!("Zu deiner Frage „{q}“: Tatsächlicher Kontext: {a}. Unter derselben Annahme: {b}."),
  ("de",None)=>format!("Tatsächlicher Kontext: {a}. Unter der angegebenen Annahme: {b}."),
  ("ja",Some(q))=>format!("以前の質問「{q}」について、実際の文脈：{a}。同じ仮定の下では：{b}。"),
  ("ja",None)=>format!("実際の文脈：{a}。指定された仮定の下では：{b}。"),
  (_,Some(q))=>format!("For your earlier question, “{q}”: factual context: {a}. Under the same hypothetical: {b}."),
  (_,None)=>format!("In the factual context: {a}. Under the stated hypothetical: {b}.")
 }
}
pub(super) fn complete(s:&mut Interaction,result:&Value)->Option<String>{
 if s.meaning["composition"]!=SCHEMA||result["baseModified"]!=false||result["complete"]!=true{return None;}
 let evidence=&s.meaning["scenarioSourceEvidence"];
 let original=if evidence["originalAssumptionEvidence"].is_object(){evidence["originalAssumptionEvidence"].clone()}else{json!({"originalAssumptionSpan":evidence["originalAssumptionSpan"],"oldMentionSpan":evidence["oldMentionSpan"],"assumptionSourceEvidence":evidence["assumptionSourceEvidence"],"exactReplacementEvidence":evidence["exactReplacementEvidence"],"baseRevision":evidence["currentBaseRevision"]})};
 let receipt=json!({"schema":SCHEMA,"scenarioSource":s.meaning["scenarioSource"],"assumptions":s.meaning["assumptions"],"retract":s.meaning["retract"],"originalAssumptionEvidence":original,"factualContextUnmodified":true});
 s.discourse["lastHypothetical"]=receipt;
 let mut text=branch_text(s,evidence["querySourceEvidence"]["priorQuestionText"].as_str(),&result["factual"],&result["alternative"]);
 for row in result["conversationPurposeComparisons"].as_array().into_iter().flatten(){let Some(original)=row["originalQuestionText"].as_str()else{continue;};text.push('\n');text.push_str(&branch_text(s,Some(original),&row["factual"],&row["alternative"]));}
 let coverage=&s.meaning["actualHypotheticalDependencyCoverage"];if coverage.is_object(){s.answers["actualHypotheticalDependencyCoverage"]=coverage.clone();if let Some(rows)=coverage["actualDeferredOriginalPurposeScopes"].as_array().filter(|v|!v.is_empty()){let n=rows.len();text.push_str(&match s.language.as_str(){"fr"=>format!(" {n} autres questions concernées nécessitent une portée indépendante ou un espace de travail supplémentaire."),"de"=>format!(" {n} weitere betroffene Fragen benötigen eine eigene Auswertung oder mehr Arbeitsspeicher."),"ja"=>format!(" 他の関連する質問{n}件には独立した評価または追加の作業領域が必要です。"),_=>format!(" {n} further affected questions require an independently qualified scope or more working memory.")});}}
 text.push_str(match s.language.as_str(){"fr"=>" Ces alternatives dépendent de vos hypothèses et ne sont pas des changements observés.","de"=>" Diese Alternativen hängen von deinen Annahmen ab und sind keine beobachteten Änderungen.","ja"=>" これらは仮定に基づく結果であり、観測された変化ではありません。",_=>" These alternatives are conditional on your assumptions, not observed changes."});Some(text)
}

pub(super) fn read_context_assumption(s:&Interaction,text:&str,memory:u64,cancel:&AtomicBool)->Result<Option<(Vec<Atom>,Value)>,String>{reading(s,text,false,memory,cancel)}
