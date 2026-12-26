//! Owner-authored conditional goals: original volitional content, trigger,
//! exception and necessary condition remain separate semantic scopes.
//! Applicability is re-evaluated from actual source evidence, never assumed
//! from a desired outcome or interpreted as permission to act.
use super::*;
const FIELD:&str="sourceConditionalGoalContext";const SCHEMA:&str="asterion.control.source-conditional-goal/1";
fn id(n:&Value)->Option<u64>{n["id"].as_u64()}
fn pos(n:&Value)->&str{n["partOfSpeech"].as_str().unwrap_or("")}
fn rel(n:&Value)->&str{n["relation"].as_str().unwrap_or("").split(':').next().unwrap_or("")}
fn word(n:&Value)->&str{n["surface"].as_str().unwrap_or("")}
fn children(nodes:&[Value],root:u64)->impl Iterator<Item=&Value>{nodes.iter().filter(move|n|n["head"].as_u64()==Some(root))}
fn subtree(nodes:&[Value],root:u64)->BTreeSet<u64>{let mut out=BTreeSet::from([root]);for _ in 0..32{let old=out.clone();out.extend(nodes.iter().filter(|n|n["head"].as_u64().is_some_and(|p|old.contains(&p))).filter_map(id));if old==out{break;}}out}
fn local_ids(nodes:&[Value],root:u64,exclude:&BTreeSet<u64>)->BTreeSet<u64>{let mut out=subtree(nodes,root);for id in exclude{if *id!=root&&out.contains(id){out=out.difference(&subtree(nodes,*id)).copied().collect();}}out}
fn projection(g:&Value,root:u64,ids:&BTreeSet<u64>,excluded:&BTreeSet<u64>,controller:Option<u64>)->Value{
 let mut copy=g.clone();let mut rows=g["tokens"].as_array().into_iter().flatten().filter(|n|id(n).is_some_and(|i|ids.contains(&i)&&!excluded.contains(&i))).cloned().collect::<Vec<_>>();
 for n in &mut rows{if id(n)==Some(root){n["head"]=json!(0);n["relation"]=json!("root");}else if controller.is_some()&&id(n)==controller{n["head"]=json!(root);n["relation"]=json!("nsubj");}}
 copy["tokens"]=json!(rows);copy["root"]=json!(root);copy
}
fn source_rows(nodes:&[Value],ids:&BTreeSet<u64>,text:&str)->Vec<Value>{nodes.iter().filter(|n|id(n).is_some_and(|i|ids.contains(&i))).filter_map(|n|{let a=n["byteSpan"][0].as_u64()?as usize;let b=n["byteSpan"][1].as_u64()?as usize;Some(json!({"token":n["id"],"originalSpan":[a,b],"originalText":text.get(a..b)?}))}).collect()}
fn marker(language:&str,n:&Value,multi:bool)->Option<&'static str>{
 let candidates=control_language_structure::conceptual_roles::subordinate_marker_candidates(language,n,multi);
 if multi&&language=="en"&&word(n).eq_ignore_ascii_case("if")&&candidates.contains(&"necessary-condition"){return Some("necessary-condition");}
 match candidates.as_slice(){["conditional-trigger"]=>Some("sufficient-trigger"),["exception-condition"]=>Some("exception-condition"),["temporal-association"]=>Some("temporal-trigger"),["temporal-association","conditional-trigger"]|["conditional-trigger","temporal-association"]=>Some("temporal-or-conditional-trigger-unresolved"),_=>None}
}
fn lex(language:&str,form:&str,part:&str,english:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<BTreeSet<String>,String>{
 if language=="en"{return Ok(english.original_candidates(form,part,cancel)?.into_keys().collect());}let p=match part{"v"=>"VERB","a"=>"ADJ",_=>"NOUN"};
 Ok(inter.english_senses(language,form,Some(p),cancel)?.iter().filter_map(|r|r["englishSourceSynset"].as_str().map(str::to_owned)).collect())
}
fn clause(s:&Interaction,language:&str,model:&control_language_structure::StructureModel,g:&Value,rank:usize,ids:&BTreeSet<u64>,root:u64,controller:Option<u64>,grant:&Value,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};
 let mut excluded=BTreeSet::new();
 for n in children(nodes,root).filter(|n|rel(n)=="mark"){
  if let Some(i)=id(n){excluded.insert(i);excluded.extend(children(nodes,i).filter(|q|matches!(rel(q),"fixed"|"advmod")).filter_map(id));}
 }
 let selected=projection(g,root,ids,&excluded,controller);
 let rows=if language=="en"{open_dialogue::modal_content_candidates(s,model,&selected,rank,memory,false,cancel)?}
 else{
  // Foreign finite clauses are parsed from exact contiguous original
  // content spans. No synthetic subject insertion or translation.
  if controller.is_some(){return Ok(None);}
  let mut spans=selected["tokens"].as_array().into_iter().flatten().filter_map(|n|Some((n["byteSpan"][0].as_u64()?as usize,n["byteSpan"][1].as_u64()?as usize))).collect::<Vec<_>>();spans.sort();
  if spans.windows(2).any(|p|s.text.get(p[0].1..p[1].0).is_none_or(|v|!v.chars().all(char::is_whitespace))){return Ok(None);}
  let (Some(a),Some(b))=(spans.first(),spans.last())else{return Ok(None);};let Some(raw)=s.text.get(a.0..b.1)else{return Ok(None);};
  foreign_roles::repair_reading(s,raw,language,grant,cancel)?.into_iter().collect()
 };
 let mut candidates=BTreeMap::new();
 for row in rows{let meaning=&row["meaning"];if meaning["act"]!="assert"||meaning["supersedesFact"].is_object(){continue;}
  let a=atoms(meaning).unwrap_or_default();if a.is_empty()||a.len()>8||a.iter().any(|a|a.validate(true).is_err()){continue;}
  candidates.entry(json!(&a).to_string()).or_insert(json!({"atoms":a,"originalClauseRoot":root,"sourceTokens":source_rows(nodes,ids,&s.text),"excludedGrammaticalMarkerTokens":excluded,"sourceControllerRole":controller,"structuralReading":row,"propositionNotWorldFact":true}));
 }
 if candidates.len()==1{Ok(candidates.into_values().next())}else{Ok(None)}
}
fn reading(s:&Interaction,language:&str,model:&control_language_structure::StructureModel,g:&Value,rank:usize,grant:&Value,english:&mut control_language_structure::lexical_knowledge::Bank,inter:&mut control_language_structure::interlingual_bank::Bank,cancel:&AtomicBool)->Result<Option<Value>,String>{
 let Some(nodes)=g["tokens"].as_array()else{return Ok(None);};let Some(matrix)=nodes.iter().find(|r|r["head"]==0&&pos(r)=="VERB")else{return Ok(None);};let Some(mid)=id(matrix)else{return Ok(None);};
 let owners=children(nodes,mid).filter(|n|rel(n)=="nsubj"&&pos(n)=="PRON"&&(n["tag"].as_str().is_some_and(|t|t.contains("Person=1"))||language=="en"&&matches!(word(n).to_lowercase().as_str(),"i"|"we"))).collect::<Vec<_>>();
 if owners.len()!=1||s.text.trim_end().ends_with(['?','？']){return Ok(None);}
 let mut anchors=BTreeSet::new();for a in ["want","wish","desire","need","require","intend","prefer"]{anchors.extend(english.original_candidates(a,"v",cancel)?.into_keys());}
 let mut forms=BTreeSet::from([word(matrix).to_lowercase()]);if let Some(sp)=&model.semantic{forms.extend(sp.lemmas(word(matrix)));}
 let mut witnesses=vec![];for f in forms{let ids=lex(language,&f,"v",english,inter,cancel)?;let overlap=ids.intersection(&anchors).cloned().collect::<Vec<_>>();if !overlap.is_empty(){witnesses.push(json!({"sourceLemma":f,"originalVolitionalSynsets":overlap,"sourceSpan":matrix["byteSpan"]}));}}
 if witnesses.is_empty(){return Ok(None);}
 let goals=children(nodes,mid).filter(|n|matches!(rel(n),"ccomp"|"xcomp")&&pos(n)=="VERB").collect::<Vec<_>>();let [goal]=goals.as_slice()else{return Ok(None);};let Some(gid)=id(goal)else{return Ok(None);};
 // Follow actual subordinate attachment, including nested guards and
 // multiple separately attached conditions; markers stay on their edges.
 let mut all=BTreeSet::from([mid,gid]);let mut frontier=vec![mid,gid];let mut edges=vec![];let mut posn=0;
 while posn<frontier.len(){let head=frontier[posn];posn+=1;
  for n in children(nodes,head).filter(|n|rel(n)=="advcl"&&pos(n)=="VERB"){
   let Some(child)=id(n)else{continue;};let marks=children(nodes,child).filter(|n|rel(n)=="mark").collect::<Vec<_>>();let [m]=marks.as_slice()else{return Ok(None);};
   let modifiers=children(nodes,id(m).unwrap_or(0)).collect::<Vec<_>>();let only=language=="en"&&modifiers.len()==1&&word(modifiers[0]).eq_ignore_ascii_case("only");
   if !modifiers.is_empty()&&!only{return Ok(None);}let Some(kind)=marker(language,m,only)else{return Ok(None);};
   if !all.insert(child)||all.len()>10{return Ok(None);}frontier.push(child);
   edges.push(json!({"scopeParent":head,"guardClauseRoot":child,"conditionKind":kind,"originalMarker":m,"originalMarkerModifiers":modifiers,"originalMarkerMeaningCandidates":control_language_structure::conceptual_roles::subordinate_marker_candidates(language,m,only),"guardNotWorldFact":true}));
  }
 }
 if edges.is_empty(){return Ok(None);}
 let mut covered=BTreeSet::new();
 let matrix_ids=local_ids(nodes,mid,&all);
 let goal_explicit_subj=children(nodes,gid).any(|n|rel(n)=="nsubj");
 let controller=if goal_explicit_subj{None}else if rel(goal)=="xcomp"&&language=="en"{
  let objects=children(nodes,mid).filter(|n|rel(n)=="obj").collect::<Vec<_>>();
  match objects.as_slice(){[obj]=>id(obj),[]=>id(owners[0]),_=>return Ok(None)}
 }else{return Ok(None);};
 let controller_ids=controller.map(|i|subtree(nodes,i)).unwrap_or_default();
 for n in nodes.iter().filter(|n|id(n).is_some_and(|i|matrix_ids.contains(&i))){
  let i=id(n).unwrap();if !covered.insert(i){return Ok(None);}
  if i==mid||i==id(owners[0]).unwrap_or(0)||controller_ids.contains(&i)||pos(n)=="PUNCT"||n["head"]==mid&&matches!(rel(n),"aux"|"advmod"|"discourse")&&matches!(word(n).to_ascii_lowercase().as_str(),"do"|"does"|"did"|"would"|"really"|"not"|"never"|"please"|"just"){continue;}
  if n["head"]==mid&&pos(n)=="AUX"{continue;}return Ok(None);
 }
 let mut gi=local_ids(nodes,gid,&all);covered.extend(gi.iter().copied());gi.extend(controller_ids);
 let Some(desired)=clause(s,language,model,g,rank,&gi,gid,controller,grant,cancel)?else{return Ok(None);};
 let mut guards=vec![];
 for edge in &edges{let Some(r)=edge["guardClauseRoot"].as_u64()else{return Ok(None);};let local=local_ids(nodes,r,&all);
  if local.iter().any(|i|!covered.insert(*i)){return Ok(None);}
  let Some(content)=clause(s,language,model,g,rank,&local,r,None,grant,cancel)?else{return Ok(None);};
  guards.push(json!({"originalScopeEdge":edge,"content":content}));
 }
 if nodes.iter().any(|n|id(n).is_none_or(|i|!covered.contains(&i))){return Ok(None);}
 let negative=children(nodes,mid).any(|n|n["tag"].as_str().is_some_and(|t|t.contains("Polarity=Neg"))||matches!(word(n).to_lowercase().as_str(),"not"|"never"));
 let contract=control_language_structure::objective::source_contract_from_graph(model,&s.text,g,&Value::Null).unwrap_or(Value::Null);
 Ok(Some(json!({"originalVolitionalMatrix":witnesses,"ownerSubjectSourceSpan":owners[0]["byteSpan"],"matrixRoot":mid,"goalRoot":gid,"matrixNegated":negative,"desiredContent":desired,"scopedGuards":guards,"originalSourceGraph":g,"originalSourceObligationContract":contract,"allOriginalSourceTokensRepresented":true,"controllerNotInvented":true,"ownerGoalNotCurrentExecutionAuthority":true})))
}
fn assess(s:&Interaction,reading:&Value)->R<Value>{
 let mut guards=vec![];let mut targets=vec![];let mut direct_state=vec![];
 for g in reading["scopedGuards"].as_array().into_iter().flatten(){
  let atoms=decode::<Vec<Atom>>(&g["content"]["atoms"],"original conditional goal guard")?;let mut results=vec![];
  for a in atoms{let result=s.knowledge.query(&a,s.time)?;results.push(json!({"atom":a,"actualProof":result}));}
  let nested=g["originalScopeEdge"]["scopeParent"]!=reading["matrixRoot"]&&g["originalScopeEdge"]["scopeParent"]!=reading["goalRoot"];
  let support=results.iter().all(|r|r["actualProof"]["status"]=="supported");let refuted=results.iter().any(|r|r["actualProof"]["status"]=="refuted");let conflicting=results.iter().any(|r|r["actualProof"]["status"]=="inconsistent");
  let status=if conflicting{"conflicting"}else if support{"supported"}else if refuted{"refuted"}else{"unknown"};
  let kind=g["originalScopeEdge"]["conditionKind"].as_str().unwrap_or("");
  let applicability=if nested{"nested-condition-scope-retained-not-flattened"}else{match(kind,status){
   ("sufficient-trigger","supported")=>"trigger-established",("sufficient-trigger","refuted")=>"trigger-not-established",("exception-condition","supported")=>"exception-established",("exception-condition","refuted")=>"exception-excluded-by-evidence",("necessary-condition","refuted")=>"necessary-condition-explicitly-refuted",("necessary-condition","supported")=>"necessary-condition-met-not-sufficient",("temporal-trigger",_)=>"temporal-trigger-needs-occurrence-scope",("temporal-or-conditional-trigger-unresolved",_)=>"condition-unresolved",_=>"condition-unresolved"}};
  if !nested{direct_state.push(applicability);}
  guards.push(json!({"originalGuard":g,"currentUnderlyingEvidence":results,"guardStatus":status,"applicability":applicability,"unknownNotFalse":true}));
 }
 for a in decode::<Vec<Atom>>(&reading["desiredContent"]["atoms"],"original conditional desired content")?{targets.push(json!({"atom":a,"actualProof":s.knowledge.query(&a,s.time)?,"desireOrIntentionNotProvedByContent":true}));}
 let nested=guards.iter().any(|g|g["applicability"]=="nested-condition-scope-retained-not-flattened");
 let applicable=if direct_state.iter().any(|v|matches!(*v,"exception-established"|"necessary-condition-explicitly-refuted")){"explicit-condition-blocks-applicability"}else if nested||direct_state.iter().any(|v|matches!(*v,"condition-unresolved"|"trigger-not-established"|"temporal-trigger-needs-occurrence-scope")){"scope-or-trigger-unresolved"}else if direct_state.iter().any(|v|*v=="trigger-established"||*v=="exception-excluded-by-evidence"){"stated-trigger-supported-read-only"}else{"necessary-condition-met-not-sufficient"};
 Ok(json!({"conditionAssessments":guards,"desiredContentAssessments":targets,"applicabilityStatus":applicable,"allScopesIndependentlyRetained":true,"actualGoalFulfillmentEstablished":false,"externalEffectsAuthorized":false}))
}
fn surface(s:&Interaction,a:&Value,grant:&Value,cancel:&AtomicBool)->R<String>{
 let a=decode::<Atom>(a,"conditional goal surface")?;if s.language=="en"{if let Some(t)=realize_scoped_leaf(s,&json!(a),grant,cancel)?{return Ok(t);}}
 else if let Some(t)=surface_graph::realize_multilingual(s,&a,grant,cancel)?.and_then(|r|r["text"].as_str().map(str::to_owned)){return Ok(t);}
 Ok(format!("{}{}({})",if a.negative{"not "}else{""},a.predicate,a.arguments.iter().map(Value::to_string).collect::<Vec<_>>().join(", ")))
}
type R<T>=Result<T,String>;
fn text(s:&Interaction,reading:&Value,assessment:&Value,grant:&Value,cancel:&AtomicBool)->R<String>{
 let desired=reading["desiredContent"]["atoms"].as_array().into_iter().flatten().map(|a|surface(s,a,grant,cancel)).collect::<Result<Vec<_>,_>>()?.join(" ");
 let mut sentences=vec![if reading["matrixNegated"]==true{format!("You have expressed a negative intention concerning: {desired}")}else{format!("Your intended outcome is conditional: {desired}")}];
 for row in assessment["conditionAssessments"].as_array().into_iter().flatten(){
  let terms=row["currentUnderlyingEvidence"].as_array().into_iter().flatten().map(|a|surface(s,&a["atom"],grant,cancel)).collect::<Result<Vec<_>,_>>()?;
  let qualification=match row["applicability"].as_str(){Some("trigger-established")=>"The stated trigger is currently supported",Some("trigger-not-established")=>"The trigger is explicitly not supported in the retained facts",Some("exception-established")=>"The stated exception is supported",Some("exception-excluded-by-evidence")=>"The stated exception is explicitly refuted",Some("necessary-condition-met-not-sufficient")=>"This necessary condition is supported, but not sufficient",Some("necessary-condition-explicitly-refuted")=>"This necessary condition is explicitly refuted",Some("nested-condition-scope-retained-not-flattened")=>"A nested condition remains separately scoped",Some("temporal-trigger-needs-occurrence-scope")=>"The temporal trigger needs actual occurrence evidence",_=>"This condition remains unresolved"};
  sentences.push(format!("{qualification}: {}",terms.join(" ")));
 }
 sentences.push("This assesses the original goal and its conditions; it does not execute the goal or treat an unobserved outcome as completed.".into());Ok(sentences.join("\n\n"))
}
fn pin(v:&Value)->R<String>{let mut row=v.clone();row.as_object_mut().map(|m|m.remove("digest"));digest("control.source-conditional-goal",&row)}
fn valid(v:&Value)->bool{v["schema"]==SCHEMA&&v["originalSource"].as_str().is_some_and(registered_utterance)&&v["digest"].as_str()==pin(v).ok().as_deref()}
pub(super) fn rows(s:&Interaction)->Vec<Value>{s.discourse[FIELD].as_array().into_iter().flatten().filter(|r|valid(r)).take(16).cloned().collect()}
fn write(s:&mut Interaction,mut r:Value)->R<()>{r["digest"]=json!(pin(&r)?);let mut prior=rows(s);prior.retain(|v|v["originalSource"]!=r["originalSource"]);prior.insert(0,r);prior.truncate(16);if !s.discourse.is_object(){s.discourse=json!({});}s.discourse[FIELD]=json!(prior);Ok(())}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->R<bool>{
 if !registered_utterance(&s.source)||!s.meaning.is_null()||!s.knowledge.complete()||s.text.len()>2048{return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);if memory/4<control_language_structure::lexical_knowledge::minimum_verification_memory()?{return Ok(false);}
 let language=if s.language=="auto"{automatic_language::candidates(s,grant)?.languages.first().cloned().unwrap_or_else(||"en".into())}else{s.language.clone()};
 if !matches!(language.as_str(),"en"|"fr"|"de"){return Ok(false);}
 let forms=s.text.split(|c:char|!c.is_alphabetic()).map(str::to_lowercase).collect::<BTreeSet<_>>();
 if !["if","unless","when","si","quand","wenn","falls","sobald"].iter().any(|v|forms.contains(*v)){return Ok(false);}
 let pack=if language=="en"{None}else{control_language_structure::multilingual_pack::get(&language,memory)?};let model=if let Some(p)=pack{&p.model}else if language=="en"{match control_language_structure::embedded::model(memory){Ok(m)=>m,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(false),Err(e)=>return Err(e)}}else{return Ok(false);};
 let graph=control_language_structure::analyze(model,&s.text,memory,cancel)?;let lattice=control_language_structure::joint_structure::analyze_hypotheses(model,&s.text,6,8,memory/4,cancel)?;
 let mut english=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut inter=control_language_structure::interlingual_bank::Bank::new(memory/2);
 let mut readings=BTreeMap::new();for(rank,g)in std::iter::once(&graph).chain(lattice["hypotheses"].as_array().into_iter().flatten().map(|r|&r["graph"])).enumerate(){if let Some(r)=reading(s,&language,model,g,rank,grant,&mut english,&mut inter,cancel)?{
  let key=json!([r["desiredContent"]["atoms"],r["matrixNegated"],r["scopedGuards"].as_array().into_iter().flatten().map(|x|json!([x["originalScopeEdge"]["scopeParent"],x["originalScopeEdge"]["conditionKind"],x["content"]["atoms"]])).collect::<Vec<_>>()]).to_string();readings.entry(key).or_insert(r);
 }}
 if readings.len()!=1{return Ok(false);}let reading=readings.into_values().next().unwrap();let assessment=assess(s,&reading)?;s.language=language.clone();
 let response=text(s,&reading,&assessment,grant,cancel)?;
 let record=json!({"schema":SCHEMA,"originalSource":s.source,"originalText":s.text,"originalLanguage":language,"conditionalGoalReading":reading,"currentAssessment":assessment,"knowledgeRevision":s.knowledge.revision,"sourceRoots":[s.source],"externalEffectsAuthorized":false});
 write(s,record.clone())?;
 s.meaning=json!({"act":"source-conditional-goal-assessment","composition":SCHEMA,"originalSource":s.source,"sourceObligationContract":reading["originalSourceObligationContract"],"conditionalGoalContent":reading["desiredContent"],"scopedGuards":reading["scopedGuards"],"readOnly":true,"externalEffectsAuthorized":false});
 s.answers=json!({"status":"source-conditional-goal-retained","conditionalGoalRecord":record,"externalEffectsAuthorized":false});s.responses.push(json!({"text":response,"basis":"native-source-conditional-goal"}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}
pub(super) fn observe(s:&mut Interaction,budget:u64,cancel:&AtomicBool)->R<()>{
 if s.phase!="done"||s.meaning["act"]!="assert"||!s.knowledge.complete()||budget<64{return Ok(());}
 let changed=atoms(&s.meaning).unwrap_or_default();if changed.is_empty(){return Ok(());}
 let mut reports=vec![];
 for mut r in rows(s){if cancel.load(Ordering::Acquire)||reports.len()>=4{break;}
  let reading=&r["conditionalGoalReading"];
  let relevant=reading["scopedGuards"].as_array().into_iter().flatten().flat_map(|g|g["content"]["atoms"].as_array().into_iter().flatten()).chain(reading["desiredContent"]["atoms"].as_array().into_iter().flatten()).filter_map(|a|decode::<Atom>(a,"retained conditional goal").ok()).any(|a|changed.iter().any(|x|x.predicate==a.predicate&&x.arguments.len()==a.arguments.len()));
  if !relevant{continue;}let new=assess(s,reading)?;let prior=r["currentAssessment"]["applicabilityStatus"].clone();r["currentAssessment"]=new.clone();r["knowledgeRevision"]=json!(s.knowledge.revision);
  if new["applicabilityStatus"]!=prior{reports.push(json!({"originalGoalSource":r["originalSource"],"originalGoalText":r["originalText"],"previousApplicability":prior,"currentApplicability":new["applicabilityStatus"],"currentSourceAssessment":new,"actualObservationSource":s.source,"newExecutionAuthorized":false}));}
  write(s,r)?;
 }
 if !reports.is_empty(){s.answers["conditionalGoalReassessments"]=json!(reports);for r in &reports{s.responses.push(json!({"text":format!("That information also changes the condition assessment for your earlier goal: “{}”. The current state is {}.",r["originalGoalText"].as_str().unwrap_or(""),r["currentApplicability"].as_str().unwrap_or("").replace('-'," ")),"basis":"native-source-conditional-goal-reassessment"}));}}
 Ok(())
}
pub(super) fn roots(s:&Interaction)->BTreeSet<String>{rows(s).iter().filter_map(|r|r["originalSource"].as_str().map(str::to_owned)).collect()}
pub(super) fn surviving(s:&Interaction,removed:&BTreeSet<String>)->Value{json!(rows(s).into_iter().filter(|r|r["originalSource"].as_str().is_some_and(|v|!removed.contains(v))).map(|mut r|{r["currentAssessment"]=Value::Null;r["knowledgeRevision"]=Value::Null;r.as_object_mut().map(|m|m.remove("digest"));r["digest"]=json!(pin(&r).unwrap_or_default());r}).collect::<Vec<_>>())}
