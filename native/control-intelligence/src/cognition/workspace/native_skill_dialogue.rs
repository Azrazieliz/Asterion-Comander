//! Ordinary conversation can save previously invented source programs as a
//! portable, executable computation skill and later execute that skill as a
//! distinct retained competency. The capsule is pure; remote service actions
//! still use the existing reviewed integration workflow path.
use super::*;
use crate::cognition::native_skill;
const CATALOG:&str="nativeComputationSkillCatalog";
const CONTINUATIONS:&str="registeredNativeSkillContinuations";
fn project_label(i:usize)->String{let labels=["first","second","third","fourth","fifth","sixth","seventh","eighth"];labels.get(i).map(|p|format!("{p} project")).unwrap_or_else(||format!("project {}",i+1))}
fn select_projects(s:&Interaction,text:&str)->Result<Option<Vec<Value>>,String>{
 let records=s.discourse["originalConstructionProjectCatalog"].as_array().cloned().unwrap_or_default();let mut chosen=Vec::new();
 for fragment in text.split(" and "){
  let fragment=fragment.trim().trim_start_matches("the ");let mut matches=Vec::new();
  if matches!(fragment,"last project"|"latest project"|"current project"|"this project"){
   let record=&s.discourse["lastOriginalSourceProgram"];if record["digest"]!=digest("control.conversation.last-source-program",&record["body"])?{return Ok(None);}
   matches.push(record["body"].clone());
  }else{for(i,record)in records.iter().enumerate(){if record["digest"]!=digest("control.conversation.original-project",&record["body"])?{return Err("E_INTEGRITY: original native project record changed before skill creation".into());}
    let alias=record["body"]["contract"]["originalDomainLabel"].as_str().map(|name|format!("{} project",name.to_ascii_lowercase()));
    if fragment==project_label(i)||alias.as_deref()==Some(fragment){matches.push(record["body"].clone());}}}
  if matches.len()!=1{return Ok(None);}chosen.push(matches.remove(0));
 }
 Ok((!chosen.is_empty()).then_some(chosen))
}
fn parse_port(text:&str)->Option<(&str,&str)>{let (stage,path)=text.trim().split_once(':')?;if stage.starts_with("step")&&(path.is_empty()||path.starts_with('/')){Some((stage,path))}else{None}}
fn definition(s:&Interaction,name:&str)->Result<Option<Value>,String>{
 let Some(v)=s.discourse[CATALOG].get(name).cloned().or_else(||s.project_competence_catalog["capsules"].get(name).cloned())else{return Ok(None);};
 native_skill::validate_capsule(&v)?;Ok(Some(v))
}
fn make(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.objective_analysis_authorized||!s.meaning.is_null(){return Ok(false);}let original=s.text.trim();let lower=original.to_ascii_lowercase();
 let composing=lower.starts_with("compose native skill ");let Some(rest)=lower.strip_prefix("create native skill ").or_else(||lower.strip_prefix("create computation skill ")).or_else(||lower.strip_prefix("build native skill ")).or_else(||lower.strip_prefix("compose native skill "))else{return Ok(false);};
 let Some((name,selection_lower))=rest.split_once(" from ")else{return Ok(false);};let name=name.trim().to_owned();
 let selection_original=&original[lower.len()-selection_lower.len()..];let selection=selection_lower.trim_end_matches(['.','!']);let (project_text,rules)=if let Some(at)=selection.find(" linking "){(&selection[..at],Some(selection_original[at+9..].trim_end_matches(['.','!'])))}else{(selection,None)};
 let infer=project_text.ends_with(" with matching ports");let project_text=project_text.strip_suffix(" with matching ports").unwrap_or(project_text);
 let candidates=if composing{let mut items=Vec::new();for one in project_text.split(" and "){let key=one.trim().trim_start_matches("the ").trim_start_matches("native skill ").trim_start_matches("skill ");let Some(cap)=definition(s,key)?else{return Ok(false);};items.push(cap);}items}else{let Some(items)=select_projects(s,project_text)?else{return Ok(false);};items};
 let mut links=Vec::new();if let Some(rules)=rules{for rule in rules.split(" and "){let Some((a,b))=rule.split_once(" to ")else{return Ok(false);};let Some((a,p))=parse_port(a)else{return Ok(false);};let Some((b,q))=parse_port(b)else{return Ok(false);};links.push(json!({"fromStage":a,"fromPath":p,"toStage":b,"toPath":q}));}}
 let mut q=json!({"name":name,"objective":s.text,"sourceRoot":s.source,"links":links,"inferMatchingPorts":infer,"grant":grant});let result=if composing{q["capsules"]=json!(candidates);native_skill::compose(&q,cancel)?}else{q["candidates"]=json!(candidates);native_skill::create(&q,cancel)?};
 retain_created(s,&name,result,Value::Null)
}
fn retain_created(s:&mut Interaction,name:&str,result:Value,intent:Value)->Result<bool,String>{
 if result["state"]!="native-computation-skill-created"{
  s.meaning=json!({"act":"native-computation-skill-proposal","composition":"portable-native-skill-construction/1","utteranceSource":s.source});s.answers=json!({"status":"native-computation-skill-binding-unresolved","candidate":result,"externalEffectsAuthorized":false});s.responses.push(json!({"text":"I established candidate source programs, but at least one requested link is ambiguous. Choose the exact producer port; no skill has been retained or executed."}));s.phase="done".into();s.blocker=Value::Null;s.pending=None;return Ok(true);
 }
 let cap=result["capsule"].clone();if let Some(old)=definition(s,&name)?{if old["digest"]!=cap["digest"]{return Err("E_REVISION: an existing skill name already identifies a different immutable capsule; choose a different name".into());}}
 if !s.discourse.is_object(){s.discourse=json!({});}if !s.discourse[CATALOG].is_object(){s.discourse[CATALOG]=json!({});}s.discourse[CATALOG][name]=cap.clone();
 let source=serde_json::to_string_pretty(&cap).map_err(|e|e.to_string())?;let file=json!({"path":format!("native-skill-{name}.json"),"sha256":asterion_store::persistence::hash(source.as_bytes()),"source":source});
 let candidate=json!({"schema":"asterion.control.portable-native-skill-source/1","state":"native-skill-capsule-source-proposed","complete":true,"sourceRoot":s.source,"capsule":cap,"generatedFiles":[file],"externalEffectsAuthorized":false,"publicationAuthorized":false,"actualExecutionEstablished":false});
 let roots=cap["body"]["stages"].as_array().into_iter().flatten().filter_map(|s|s["sourceRoot"].as_str()).chain(cap["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str)).collect::<BTreeSet<_>>();
 s.meaning=json!({"act":"construct-original-native-mechanism","composition":"portable-native-skill-construction/1","utteranceSource":s.source,"operandSources":roots,"skillDigest":cap["digest"],"actualOriginalSkillConstructionIntent":intent});s.answers=json!({"status":"original-native-source-constructed","candidate":candidate,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 s.responses.push(json!({"text":format!("I retained the executable native skill {name} with {} source-program stages and {} typed dataflow links, and produced a portable capsule. Supply fresh inputs with ‘run native skill {name} with {{...}}’. Creation does not establish independent execution or authorize external effects.",cap["body"]["stages"].as_array().map(Vec::len).unwrap_or(0),cap["body"]["links"].as_array().map(Vec::len).unwrap_or(0))}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;experience(s,"integration.native-computation-skill-creation",1,Some(true),Value::Null);Ok(true)
}
// A portable competency can be retained from an ordinary contextual
// request, not only from the legacy command grammar. The actual original
// structural predicate and skill role must be grounded, and the original
// program referent must be unique before any local artifact is constructed.
fn contextual_make(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.objective_analysis_authorized||!registered_utterance(&s.source)||!s.meaning.is_null(){return Ok(false);}
 let last=s.discourse["lastOriginalSourceProgram"].clone();
 let catalog=s.discourse["originalConstructionProjectCatalog"].as_array().cloned().unwrap_or_default();
 if last.is_null()&&catalog.is_empty(){return Ok(false);}
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let language=super::source_requested_operation::language_for_structure(s,grant)?;
 let model=if language=="en"{control_language_structure::embedded::model(memory/2).ok()}else{control_language_structure::multilingual_pack::get(&language,memory/2).ok().flatten().map(|p|&p.model)};
 let Some(model)=model else{return Ok(false);};
 let mut anchors=["create","save","retain","preserve","convert","package","reuse"].iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"v","sourceRole":"predicate"})).collect::<Vec<_>>();
 anchors.extend(["skill","competency","capability","procedure"].iter().map(|lemma|json!({"lemma":lemma,"partOfSpeech":"n","sourceRole":"argument"})));
 let ontology=json!([{"operationId":"retain-contextual-native-computation-skill","requiresOriginalArgumentRole":true,"anchorConcepts":anchors}]);
 let proof=super::source_requested_operation::select(s,model,&ontology,grant,cancel)?;
 if proof["actualOriginalOperationGroundingComplete"]!=true||proof["actualOtherPrimaryRequestedOperationPresent"]!=false||proof["actualOtherPrimaryDirectivePresent"]==true{return Ok(false);}
 let Some(rows)=proof["actualQualifiedRequestedOperationScopes"].as_array().filter(|v|v.len()==1)else{return Ok(false);};
 let row=&rows[0];if row["actualRequestedNativeOperation"]!="retain-contextual-native-computation-skill"||super::source_requested_operation::operation_is_explanatory_inquiry(row){return Ok(false);}
 let clause_id=&row["actualOriginalSourceOwnedOperationScope"]["originalClauseId"];let contract=&proof["actualOriginalRequestContract"];
 let Some(clause)=contract["candidateObligations"].as_array().into_iter().flatten().find(|r|r["clauseId"]==*clause_id)else{return Ok(false);};
 let argument_spans=clause["originalArgumentRoles"].as_array().into_iter().flatten().filter(|role|role["role"].as_str().is_some_and(|r|r!="subject"&&!r.starts_with("nsubj"))).map(|r|&r["originalSpan"]).collect::<Vec<_>>();
 let demonstrative=contract["sourceTokens"].as_array().into_iter().flatten().any(|token|argument_spans.contains(&&token["originalSpan"])&&token["partOfSpeech"]=="PRON"&&token["observedStructuralTag"].as_str().is_some_and(|tag|tag.contains("PronType=Dem")||tag.contains("Person=3")&&!tag.contains("PronType=Rel")&&!tag.contains("PronType=Int")));
 let original_text=s.text.to_lowercase();let original_tokens=original_text.split(|ch:char|!ch.is_alphanumeric()&&ch!='_'&&ch!='-').collect::<BTreeSet<_>>();
 let mut candidates=BTreeMap::<String,Value>::new();
 for record in catalog{if record["digest"]!=digest("control.conversation.original-project",&record["body"])?{return Err("E_INTEGRITY: original native project context changed".into());}
  let body=&record["body"];if let Some(label)=body["contract"]["originalDomainLabel"].as_str(){let label=label.to_lowercase();let tokens=label.split(|ch:char|!ch.is_alphanumeric()&&ch!='_'&&ch!='-').filter(|v|!v.is_empty()).collect::<Vec<_>>();if !tokens.is_empty()&&tokens.iter().all(|word|original_tokens.contains(word)){candidates.insert(digest("control.contextual-skill-original-source",body)?,body.clone());}}
 }
 if candidates.is_empty()&&demonstrative&&last.is_object(){if last["digest"]!=digest("control.conversation.last-source-program",&last["body"])?{return Err("E_INTEGRITY: last original native source context changed".into());}candidates.insert(digest("control.contextual-skill-original-source",&last["body"])?,last["body"].clone());}
 if candidates.len()!=1{return Ok(false);}
 let (pin,program)=candidates.into_iter().next().unwrap();
 let label=program["contract"]["originalDomainLabel"].as_str().unwrap_or("source").chars().filter_map(|ch|if ch.is_ascii_alphanumeric(){Some(ch.to_ascii_lowercase())}else if ch.is_whitespace()||ch=='-'||ch=='_'{Some('-')}else{None}).take(40).collect::<String>();
 let name=format!("{}-{}-skill",if label.is_empty(){"source"}else{&label},&pin[..16]);
 let result=native_skill::create(&json!({"name":name,"objective":s.text,"sourceRoot":s.source,"candidates":[program],"links":[],"inferMatchingPorts":false,"grant":grant}),cancel)?;
 retain_created(s,&name,result,proof)
}
/// Admit only retained actual read receipts with source lineage in the
/// shared native conversation. A previous service-skill run may have more
/// than one observed source; an ambiguous request ID never guesses a source.
fn retained_observations(s:&Interaction)->Result<Vec<Value>,String>{
 if s.discourse["lastEvidenceObservationKind"]=="skill"{
  let previous=&s.discourse["lastIntegrationSkillRun"];let sources=previous["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();let mut result=Vec::new();
  for wrapped in previous["run"]["observations"].as_array().into_iter().flatten(){let receipt=&wrapped["observation"];let Some(id)=receipt["requestId"].as_str()else{continue;};let roots=s.knowledge.bases.iter().filter(|f|f.epistemic==Epistemic::Observed&&f.valid.contains(s.time)&&f.atom.arguments.first().and_then(Value::as_str)==Some(id)&&f.atom.predicate.starts_with("tool_observed_")).flat_map(|f|f.sources.iter().map(String::as_str)).filter(|r|sources.contains(r)).collect::<BTreeSet<_>>();if roots.len()==1{result.push(json!({"receipt":receipt,"sourceRoot":roots.first()}));}}
  return Ok(result);
 }
 let observation=&s.discourse["lastIntegrationObservation"];let Some(root)=observation["sourceRoot"].as_str()else{return Ok(vec![]);};let receipt=&observation["receipt"];let Some(id)=receipt["requestId"].as_str()else{return Ok(vec![]);};
 if !s.knowledge.bases.iter().any(|f|f.epistemic==Epistemic::Observed&&f.valid.contains(s.time)&&f.sources.iter().any(|src|src==root)&&f.atom.arguments.first().and_then(Value::as_str)==Some(id)&&f.atom.predicate.starts_with("tool_observed_")){return Ok(vec![]);}
 Ok(vec![json!({"receipt":receipt,"sourceRoot":root})])
}
/// An existing native capsule is a pure execution candidate in the common
/// source agenda. Only exact structured input and an actual retained capsule
/// admit this route; the existing run() validates the capsule and its input.
pub(super) fn has_structured_native_computation(s:&Interaction)->bool{
 if super::source_requested_operation::structured_literal_tail(&s.text).is_none(){return false;}
 let lower=s.text.trim().to_ascii_lowercase();
 let Some(rest)=lower.strip_prefix("run native skill ").or_else(||lower.strip_prefix("execute native skill ")).or_else(||lower.strip_prefix("run computation skill "))else{return false;};
 let Some((name,_))=rest.split_once(" with ")else{return false;};
 definition(s,name.trim()).ok().flatten().is_some()
}
pub(super) fn structured_native_computation(s:&mut Interaction,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null()||!has_structured_native_computation(s){return Ok(false);}
 run(s,grant,c)
}
fn run(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 let original=s.text.trim();let lower=original.to_ascii_lowercase();let Some(rest)=lower.strip_prefix("run native skill ").or_else(||lower.strip_prefix("execute native skill ")).or_else(||lower.strip_prefix("run computation skill "))else{return Ok(false);};
 let Some(at)=rest.find(" with ")else{return Ok(false);};let name=rest[..at].trim().to_owned();let raw=original[lower.len()-rest.len()+at+6..].trim();let observed=raw.starts_with("observed ");let raw=raw.strip_prefix("observed ").unwrap_or(raw);let input:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: fresh native skill JSON inputs")?;
 let Some(cap)=definition(s,&name)?else{return Ok(false);};
 // Validate the actual selected host-qualified portable artifact before
 // starting native execution. Its immutable capsule digest covers every
 // native stage/derived input; the one exact host pin carries its original
 // project source dependencies. Uninvoked catalog entries are not operands.
 let project_selected=s.project_competence_catalog["capsules"].get(&name).is_some_and(|v|v==&cap);
 let project_pin=if project_selected{
  let alias=name.strip_prefix("project:").ok_or("E_SCOPE: original retained project native skill alias")?;
  let candidates=s.project_competence_catalog["descriptors"].as_array().into_iter().flatten().filter(|d|d["alias"]==alias&&d["artifactDigest"]==cap["digest"]&&d["currentProjectScoped"]==true&&d["externalEffectsAuthorized"]==false).collect::<Vec<_>>();
  let [descriptor]=candidates.as_slice()else{return Err("E_INTEGRITY: exact selected project computation descriptor".into());};let pin=&descriptor["sourceWorkIdentity"];
  if !pin.is_object()||pin["artifactDigest"]!=cap["digest"]||s.project_competence_catalog["capsulePins"].as_array().into_iter().flatten().filter(|p|*p==pin).count()!=1||pin["sourceDependencies"].as_array().is_none_or(|v|v.is_empty()||v.iter().any(|r|r.as_str().is_none_or(str::is_empty))){return Err("E_INTEGRITY: exact selected project computation source pin".into());}
  Some(pin.clone())
 }else{None};
 let id=digest("control.conversation.native-skill-request",&json!({"source":s.source,"capsule":cap["digest"],"inputs":input}))?;
 let request=format!("native-{}",&id[..32]);
 let r=if observed{
  let observations=retained_observations(s)?;if observations.is_empty(){return Err("E_EVIDENCE: no retained actual connector read receipts to bind".into());}
  let mut bindings=input["bindings"].as_array().ok_or("E_TYPE: observed native skill invocation requires bindings")?.clone();
  for b in &mut bindings{if b["requestId"]=="latest"{if observations.len()!=1{return Err("E_SCOPE: multiple retained connector observations; identify the exact request".into());}b["requestId"]=observations[0]["receipt"]["requestId"].clone();}}
  crate::cognition::native_skill_observation::start(&json!({"requestId":request,"capsule":cap,"inputs":input["inputs"],"observations":observations,"observationBindings":bindings,"grant":grant}),cancel)?
 }else{native_skill::start_explicit(&json!({"requestId":request,"capsule":cap,"inputs":input,"grant":grant}),cancel)?};
 let mut roots=if let Some(pin)=&project_pin{pin["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>()}
 else{cap["body"]["stages"].as_array().into_iter().flatten().filter_map(|s|s["sourceRoot"].as_str()).chain(cap["body"]["creationSource"].as_str()).chain(cap["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str)).map(str::to_owned).collect::<BTreeSet<_>>()};
 roots.extend(r["observationBindingReceipt"]["body"]["bindings"].as_array().into_iter().flatten().filter_map(|v|v["sourceRoot"].as_str()).map(str::to_owned));
 s.meaning=json!({"act":"run-native-computation-skill","composition":"portable-native-skill-execution/1","source":s.source,"utteranceSource":s.source,"skillDigest":cap["digest"],"operandSources":roots});s.answers=json!({"status":"native-computation-skill-running","skillName":name,"skillDigest":cap["digest"],"requestId":request,"observationBindingReceipt":r["observationBindingReceipt"],"externalEffectsAuthorized":false});if let Some(pin)=project_pin{s.answers["projectCompetenceBinding"]=json!({"project":s.project_competence_catalog["project"],
 "selectedProjectCapsulePins":[pin],"sourceDependencies":pin["sourceDependencies"],"actualExactInvokedCapsuleDependencyOnly":true,"historicalValuesReused":false});}
 s.pending=Some(r["checkpoint"].clone());s.phase="native-computation-skill-execution".into();s.blocker=Value::Null;s.responses.clear();s.response_meanings.clear();s.response_index=0;Ok(true)
}
/// Explicit owner request; Android's paired host still verifies draft identity or exact approval.
fn registry(s:&mut Interaction)->Result<bool,String>{
 let text=s.text.trim();let lower=text.to_ascii_lowercase();
 let plan=if let Some(name)=lower.strip_prefix("register native skill ").and_then(|v|v.strip_suffix(" in skill studio")){
  let Some(cap)=definition(s,name.trim())?else{return Ok(false);};let identity=cap["digest"].as_str().ok_or("E_INTEGRITY: native capsule identity")?;
  json!({"kind":"native-computation-skill-registry-draft","skill_id":format!("native:skill-{}",&identity[..16]),"description":text.chars().take(180).collect::<String>(),"capsule":cap,"expected_version":0,"originalSource":s.source})
 }else if let Some(id)=lower.strip_prefix("resume registered native skill "){
  let id=id.trim();let Some(saved)=s.discourse[CONTINUATIONS].get(id).cloned()else{return Ok(false);};
  if saved["skillId"]!=id||saved["checkpoint"]["value"]["requestId"]!=saved["requestId"]||saved["approvalReceipt"]["skillId"]!=id||saved["approvalReceipt"]["exactApprovedPortableDefinitionObserved"]!=true{return Err("E_INTEGRITY: registered native skill continuation identity".into());}
  native_skill::validate_capsule(&saved["checkpoint"]["value"]["capsule"])?;
  json!({"kind":"native-computation-skill-registry-run","skill_id":id,"originalSource":s.source,"request_id":saved["requestId"],"retainedContinuation":saved})
 }else if let Some(rest)=lower.strip_prefix("run registered native skill ").or_else(||lower.strip_prefix("execute registered native skill ")){
  let Some((id,_))=rest.split_once(" with ")else{return Ok(false);};let id=id.trim();
  if !id.starts_with("native:")||id.len()>72||!id.chars().all(|c|c.is_ascii_lowercase()||c.is_ascii_digit()||matches!(c,'_'|':'|'-')){return Ok(false);}
  let raw=&text[text.len()-rest.len()+rest.find(" with ").unwrap()+6..];let inputs:Value=serde_json::from_str(raw).map_err(|_|"E_TYPE: registered native skill fresh JSON inputs")?;
  if !inputs.is_object(){return Ok(false);}
  json!({"kind":"native-computation-skill-registry-run","skill_id":id,"inputs":inputs,"originalSource":s.source,"request_id":format!("native-{}",&digest("control.native-skill.registry-run",&json!({"source":s.source,"skill":id,"inputs":inputs}))?[..32])})
 }else{return Ok(false);};
 s.meaning=json!({"act":"invoke","arguments":plan,"composition":"portable-native-skill-registry/1","utteranceSource":s.source,"hostAuthorityGranted":false});
 s.answers=json!({"status":"native-computation-skill-registry-requested","externalEffectsAuthorized":false});s.plan=plan;s.phase="awaiting-action".into();s.blocker=Value::Null;Ok(true)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{if !s.meaning.is_null(){return Ok(false);}if registry(s)?||run(s,grant,cancel)?||make(s,grant,cancel)?{return Ok(true);}contextual_make(s,grant,cancel)}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let held=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let Some(available)=memory.checked_sub(held).filter(|n|*n>0)else{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());};
 let work=grant["work"].as_u64().unwrap_or(10000);let child=native_skill::resume(&json!({"checkpoint":s.pending.as_ref().ok_or("E_CONTINUATION: native skill cursor absent")?,"grant":{"steps":work.max(1),"memoryBytes":available}}),cancel)?;
 let used=child["stepsThisGrant"].as_u64().unwrap_or(0);if used>work.max(1){return Err("E_RESOURCE: native skill execution exceeded interaction grant".into());}experience(s,"integration.native-computation-skill-execution",used,match child["state"].as_str(){Some("completed")if child["actualUnobservedDataExecutionOccurred"]!=true=>Some(true),Some("blocked")=>Some(false),_=>None},child["blocker"].clone());
 match child["state"].as_str(){Some("suspended")=>{s.pending=Some(child["checkpoint"].clone());s.blocker=child["blocker"].clone();crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);},
 Some("completed")=>{if !s.answers["observationBindingReceipt"].is_null()&&s.answers["observationBindingReceipt"]["body"]["externalInputDigest"]!=child["externalInputDigest"]{return Err("E_INTEGRITY: observed input lineage does not match native skill execution".into());}s.answers["status"]=json!("native-computation-skill-executed");s.answers["execution"]=child.clone();let result=serde_json::to_string(&child["results"]).map_err(|e|e.to_string())?;let display=result.chars().take(12000).collect::<String>();let scope=if child["actualUnobservedDataExecutionOccurred"]==true{" The new data extends beyond the previously observed input structure; this is actual execution, not independently qualified transfer."}else{""};s.responses.push(json!({"text":format!("I executed the exact retained native skill through all {} stages on the new inputs. Results: {}{}{}",child["stageReceipts"].as_array().map(Vec::len).unwrap_or(0),display,if result.chars().count()>12000{" … (the complete receipt is retained)"}else{""},scope)}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;},
 Some("blocked")=>{s.answers["status"]=json!("native-computation-skill-blocked");s.answers["execution"]=child;s.responses.push(json!({"text":"The native skill did not complete. Its actual stage blocker and completed stage receipts are retained; no result was fabricated."}));s.phase="done".into();s.pending=None;s.blocker=Value::Null;},_=>return Err("E_INVARIANT: native computation skill execution state".into())}Ok(())
}
pub(super) fn roots(s:&Interaction)->impl Iterator<Item=&str>{s.discourse[CATALOG].as_object().into_iter().flat_map(|m|m.values()).flat_map(|cap|cap["body"]["creationSource"].as_str().into_iter().chain(cap["body"]["stages"].as_array().into_iter().flatten().filter_map(|s|s["sourceRoot"].as_str())).chain(cap["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str))).chain(s.discourse[CONTINUATIONS].as_object().into_iter().flat_map(|m|m.values()).filter_map(|row|row["sourceRoot"].as_str()))}
pub(super) fn retract(s:&mut Interaction,removed:&BTreeSet<String>){if let Some(m)=s.discourse[CATALOG].as_object_mut(){m.retain(|_,cap|!cap["body"]["creationSource"].as_str().is_some_and(|p|removed.contains(p))&&!cap["body"]["stages"].as_array().into_iter().flatten().filter_map(|v|v["sourceRoot"].as_str()).any(|p|removed.contains(p))&&!cap["body"]["derivedSkillSources"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|p|removed.contains(p)));}if let Some(m)=s.discourse[CONTINUATIONS].as_object_mut(){m.retain(|_,r|!r["sourceRoot"].as_str().is_some_and(|p|removed.contains(p)));}}
