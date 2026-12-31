//! Conditional acoustic readings reuse the ordinary source-role process on an isolated
//! Interaction. The original source is not an utterance, and no response, action,
//! experience, knowledge update, or newly invented source leaves this projection.
use super::*;

fn canonical_operand(v:&Value)->Value{
 fn normalize(value:&mut Value){
  // These fields are presentation, not denotation, in the ordinary scoped
  // role engine's operand schema. Preserve number, all constraints,
  // quantified group operator, identity and typed argument positions.
  if let Some(obj)=value.as_object_mut(){
   if obj.contains_key("mode")&&obj.contains_key("term")&&obj.contains_key("constraints"){
    obj.remove("display");obj.remove("actualNominalHeadPartOfSpeech");
    if matches!(obj.get("mode").and_then(Value::as_str),Some("named-entity"|"source-resolved-entity"|"exact-entity")){obj.insert("mode".into(),json!("exact-entity"));}
   }
   for child in obj.values_mut(){normalize(child);}
  }else if let Some(rows)=value.as_array_mut(){for child in rows{normalize(child);}}
 }
 let mut value=v.clone();normalize(&mut value);value
}
fn atom_digest(row:&Value)->Option<String>{
 let a=decode::<Atom>(row,"conditional acoustic proposition").ok()?;a.validate(false).ok()?;
 let canonical=if a.predicate=="source_scoped_predication"{
  let [predicate,frame]=a.arguments.as_slice()else{return None;};
  let mut roles=frame["roles"].as_array()?.iter().map(|r|Some(json!({"role":r["role"].as_str()?,"operand":canonical_operand(r.get("operand")?)}))).collect::<Option<Vec<_>>>()?;
  roles.sort_by_key(Value::to_string);
  // Source display text and original source span witnesses are deliberately
  // excluded. A different lexical spelling alone must not trigger repair.
  // The actual native role and operator graph remains intact.
  let scope=frame.get("scope")?.as_object()?;
  json!({"predicate":a.predicate,"negative":a.negative,"lexicalPredicate":predicate,"roles":roles,"scope":canonical_operand(&Value::Object(scope.clone())),"actualSourceEventIdentity":frame["actualSourceEventIdentity"]})
 }else{serde_json::to_value(a).ok()?};
 Some(asterion_store::persistence::hash(canonical.to_string().as_bytes()))
}
fn atom_signatures(v:&Value,ordered:bool)->Option<Vec<String>>{
 let atoms=v.as_array()?;if atoms.is_empty(){return None;}
 let mut pins=atoms.iter().map(atom_digest).collect::<Option<Vec<_>>>()?;
 if !ordered{pins.sort();pins.dedup();}Some(pins)
}
fn signature(m:&Value)->Option<Value>{
 let act=m["act"].as_str()?;
 if m["unresolvedReferences"].as_array().is_some_and(|v|!v.is_empty()){return None;}
 // Preserve actual native operators, scope, polarity, typed projection and
 // constraints. A flattened bag of atom digests equated a quantified,
 // excluded-binding or temporal reading with a materially different query.
 // Source receipts and confidence labels are not part of proposition meaning.
 let mut scope=serde_json::Map::new();
 for key in ["excludedBinding","sourceTypedAnswerConstraints","classConstraints","queryClassConstraints","actualRelativeQueryProjection","dependencyAtomsNotConjoined","temporalScope","evaluationTime","answerProjection","queryProjection","answerVariables"]{
  if let Some(v)=m.get(key).filter(|v|!v.is_null()){
   let value=if key=="sourceTypedAnswerConstraints"{
    let mut list=v.as_array()?.iter().map(|r|Some(json!({"answerVariable":r["answerVariable"].as_str()?,"classDescriptor":r["classDescriptor"].as_str()?,"definiteness":r["actualOriginalNominalDefiniteness"],"restrictive":r["actualRestrictiveNominal"]}))).collect::<Option<Vec<_>>>()?;list.sort_by_key(Value::to_string);json!(list)
   }else{v.clone()};scope.insert(key.into(),value);
  }
 }
 let quantified=if act=="scoped-quantified-query"{
  let readings=m["readings"].as_array()?.iter().map(|r|{
   let premise=atom_signatures(&r["premises"],false)?;
   let conclusion=atom_digest(&r["conclusion"])?;
   let op=r["quantifier"].as_str()?;
   Some(json!({"quantifier":op,"premiseDigests":premise,"conclusionDigest":conclusion,"boundVariable":r["quantifierScope"]["boundVariable"],"quantifierOperatorNegated":r["quantifierScope"]["quantifierOperatorNegated"],"quantifierNegatesConclusion":r["quantifierScope"]["quantifierNegatesConclusion"],"restrictiveNegationPreserved":r["quantifierScope"]["restrictiveNegationPreserved"],"temporalScope":r["temporalScope"]}))
  }).collect::<Option<Vec<_>>>()?;
  if readings.is_empty(){return None;}let mut pins=readings.into_iter().map(|v|asterion_store::persistence::hash(v.to_string().as_bytes())).collect::<Vec<_>>();pins.sort();pins.dedup();pins
 }else{Vec::new()};
 let pins=if act=="scoped-quantified-query"&&m["atoms"].is_null(){vec![]}else{atom_signatures(&m["atoms"],act=="alternative-query")?};
 Some(json!({"act":act,"atomDigests":pins,"quantifiedReadingDigests":quantified,"nativeScopeDigest":asterion_store::persistence::hash(Value::Object(scope).to_string().as_bytes()),"explain":m["explain"].as_bool().unwrap_or(false)}))
}
pub(super) fn final_signature(m:&Value)->Option<Value>{signature(m)}
/// Keep the *original* native language input across all renewable audio
/// comparison grants. Resolving an auto-language request in the ordinary
/// controller is not a new owner instruction or a changed context.
pub(super) fn original_comparison_language(s:&Interaction)->String{
 if input_hash(&json!("auto")).ok().is_some_and(|pin|s.input_bindings.get("language")==Some(&pin)){return "auto".into();}
 s.language.clone()
}
/// Prepare only the native semantic inputs required by the ordinary
/// contextual composer. Copying the entire current Interaction duplicated
/// the raster evidence, open engineering Work, answers, and session-local
/// lexical alternatives before discarding them. The original state already
/// passed host validation, so retain its exact knowledge/discourse/model
/// inputs without repeating a second serialized host admission.
fn preview(s:&Interaction,text:&str,memory:u64,roots:BTreeSet<String>,projected_discourse:Option<Value>)->Result<Interaction,String>{
 let source=format!("acoustic-preview:{}",digest("control.live-conditional-acoustic-candidate",&json!([s.source,text]))?);
 let id=digest("control.live-conditional-acoustic-objective",&json!([source,s.id]))?;
 Ok(Interaction{schema:SCHEMA.into(),id,text:text.into(),language:original_comparison_language(s),source,model:s.model.clone(),
  knowledge:s.knowledge.clone(),operators:vec![],phase:"parse-native".into(),discourse:projected_discourse.unwrap_or_else(||s.discourse.clone()),source_text_origin_offset:0,executive:None,
  project_intent_continuity:Value::Null,project_competence_catalog:Value::Null,compound:Value::Null,learning:adaptation::Learning::default(),
  context_feedback_parent:None,context_learning_receipt:Value::Null,paraphrase_receipt:Value::Null,paraphrase_parent:None,
  objective_catalog:Value::Null,integration_catalog:Value::Null,objective_analysis_authorized:false,objective_analysis:Value::Null,objective_parent:None,
  learned_dialogue:Value::Null,pending:None,meaning:Value::Null,interpretations:Value::Null,answers:Value::Null,response_meanings:vec![],response_index:0,responses:vec![],
  plan:Value::Null,capability_plans:Value::Null,blocker:Value::Null,turn:0,total_work:0,experiences:BTreeMap::new(),input_bindings:BTreeMap::new(),time:s.time,revision_receipt:Value::Null,
  context_revisions:BTreeSet::new(),latest_context_revision:String::new(),evidence:evidence::Evidence::default(),image_projection:None,document_semantic_cursor:None,document_query_proof:None,document_preliminary_scope_attempted:false,
  model_wire_extent:std::sync::OnceLock::new(),meaning_memory_grant:memory/2,exact_host_context_validation_reused:s.exact_host_context_validation_reused,
  live_acoustic_source:Value::Null,acoustic_context_preview_roots:roots,acoustic_context_preview_project:meaning_context::project_identity(s)})
}
pub(super) struct ProjectionContext{roots:BTreeSet<String>,deferred:bool}
pub(super) fn projection_context(s:&Interaction,memory:u64,c:&AtomicBool)->Result<ProjectionContext,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: acoustic contextual reading".into());}
 if s.discourse["sourceNativeSemanticMeaningContext"].is_null(){return Ok(ProjectionContext{roots:BTreeSet::new(),deferred:false});}
 let extent=serialized_extent(&s.model)?.saturating_add(serialized_extent(&s.knowledge)?).saturating_add(serialized_extent(&s.discourse)?).saturating_mul(8);
 if extent>memory/2{return Ok(ProjectionContext{roots:BTreeSet::new(),deferred:true});}
 let mut roots=match meaning_context::retained(s){Ok(Some(g))=>g.sources.values().map(|p|p.root.clone()).collect::<BTreeSet<_>>(),_=>return Ok(ProjectionContext{roots:BTreeSet::new(),deferred:true})};
 if s.source.starts_with("acoustic-preview:")||!s.acoustic_context_preview_roots.is_empty(){roots.retain(|r|s.acoustic_context_preview_roots.contains(r));}
 roots.remove(&s.source);Ok(ProjectionContext{roots,deferred:false})
}
pub(super) fn contextual(s:&Interaction,text:&str,work:u64,memory:u64,c:&AtomicBool)->Result<Value,String>{
 let context=projection_context(s,memory,c)?;contextual_with_projection(s,text,work,memory,&context,c)
}
pub(super) fn contextual_with_projection(s:&Interaction,text:&str,work:u64,memory:u64,context:&ProjectionContext,c:&AtomicBool)->Result<Value,String>{contextual_with_projection_language(s,text,work,memory,context,None,c)}
/// A selected alternate acoustic model supplies a conditional language
/// hypothesis about its exact candidate, not an instruction from the owner.
/// The same isolated contextual/direct native role parser can examine that
/// hypothesis without changing the original interaction's language.
pub(super) fn contextual_with_projection_language(s:&Interaction,text:&str,work:u64,memory:u64,context:&ProjectionContext,locale:Option<&str>,c:&AtomicBool)->Result<Value,String>{
 let language=locale.filter(|v|matches!(*v,"en"|"fr"|"de"|"ja")).map(str::to_owned).unwrap_or_else(||original_comparison_language(s));
 if work==0||text.trim().is_empty(){return Ok(json!({"actualWork":0,"complete":false,"signatures":[]}));}
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: acoustic contextual reading".into());}
 let mut remaining=work;let mut meanings=BTreeSet::<String>::new();let mut complete=false;let mut contextual_complete=false;let mut context_deferred=context.deferred;let root_count=context.roots.len();
 // A large visual/engineering session must not disable independent direct
 // linguistic meaning. Its exact source-context extent/roots are evaluated
 // once per actual final source, not for each acoustic alternative.
 if !context.roots.is_empty(){
  let mut temp=preview(s,text,memory,context.roots.clone(),None)?;temp.language=language.clone();
  let contextual_grant=remaining/2;let grant=json!({"work":contextual_grant,"memoryBytes":memory/2});
  match dialogue::contextual_template_first(&mut temp,&grant,c){
   Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),
   Ok(false)=>{},
   Ok(true)=>{
    if temp.phase=="interpret"&&temp.meaning["actualCompleteCurrentSourceFragmentAndInheritedMeaningQualified"]==true{
     if let Some(v)=signature(&temp.meaning){meanings.insert(v.to_string());complete=true;contextual_complete=true;}else{context_deferred=true;}
    }else if temp.phase!="parse-native"||temp.discourse["actualNativeContextTemplateCursor"].is_object(){context_deferred=true;}
   },
   Err(_)=>{context_deferred=true;}
  }
  if temp.total_work>contextual_grant{return Ok(json!({"actualWork":contextual_grant,"complete":false,"signatures":[]}));}
  remaining-=contextual_grant;
 }
 if !complete&&remaining>0{
  let q=json!({"model":s.model,"text":text,"language":language,"grant":{"work":remaining,"memoryBytes":memory/2},"compoundComprehension":false});
  match language::parse(&q,c){Ok(parsed)=>{
   let actual=parsed["progress"]["grantWork"].as_u64().unwrap_or(0);if actual>remaining{return Err("E_RESOURCE: acoustic alternative parse grant".into());}remaining-=actual;
   let readings=parsed["interpretations"].as_array().map(Vec::as_slice).unwrap_or(&[]);complete=parsed["completeSearch"]==true&&!readings.is_empty();
   for row in readings{if row["surfaceReplayed"]==true{if let Some(v)=signature(&row["meaning"]){meanings.insert(v.to_string());continue;}}complete=false;}
  },Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{}}
 }
 Ok(json!({"complete":complete&&!meanings.is_empty()&&!context_deferred,"signatures":meanings.into_iter().filter_map(|v|serde_json::from_str::<Value>(&v).ok()).collect::<Vec<_>>(),"actualWork":work-remaining,"actualCurrentContextRoots":root_count,"actualContextRoleMeaningComplete":contextual_complete,"actualContextComparisonDeferred":context_deferred,"actualReadOnlySemanticProjectionWithoutCurrentRasterOrWorkClone":true,"actualConditionalCandidateLanguageHypothesis":locale,"ownerLanguageInstructionEstablished":false,"candidateTextRetained":false}))
}
/// Reacquire an interrupted original candidate against the exact earlier
/// source-meaning context, using the ordinary native contextual role reader.
/// Unlike a preview of the current incoming speech, later unrelated turns
/// are excluded. This isolated projection never performs an action, writes
/// knowledge or substitutes a previously unaccepted transcript.
pub(super) fn interrupted_original_contextual_reading(s:&Interaction,text:&str,pin:&Value,work:u64,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 if work==0||c.load(Ordering::Acquire){return if c.load(Ordering::Acquire){Err("E_CANCELLED: native interrupted original contextual understanding".into())}else{Ok(None)};}
 let Some((graph,roots))=meaning_context::project_interrupted_original_context(s,pin,memory)?else{return Ok(None);};
 let extent=serialized_extent(&s.model)?.saturating_add(serialized_extent(&s.knowledge)?).saturating_add(serialized_extent(&graph)?).saturating_mul(8);
 if extent>memory/2{return Ok(None);}
 let allowed=pin["actualOriginalAllowedContextSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 if !roots.is_subset(&allowed){return Ok(None);}
 let mut temp=preview(s,text,memory,roots.clone(),Some(json!({"sourceNativeSemanticMeaningContext":graph})))?;
 temp.language="auto".into();
 // The earlier graph determines referent scope. Do not recover a later
 // owner assertion from today's knowledge as though it was available then.
 let removed=temp.knowledge.bases.iter().flat_map(|f|f.sources.iter()).chain(temp.knowledge.rules.iter().flat_map(|r|r.sources.iter())).filter(|r|!allowed.contains(*r)).cloned().collect::<BTreeSet<_>>();
 if !removed.is_empty(){temp.knowledge.revise(&removed,&BTreeSet::new(),vec![],vec![])?;}
 let local=json!({"work":work,"memoryBytes":memory/2});let understood=match dialogue::contextual_template_first(&mut temp,&local,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>false};
 if !understood||temp.total_work>work||temp.phase!="interpret"||temp.meaning["actualCompleteCurrentSourceFragmentAndInheritedMeaningQualified"]!=true||!compound::is_read_only(&temp.meaning){return Ok(None);}
 let refs=temp.meaning["clarifiedBy"]["referenceSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();if refs.is_empty()||!refs.is_subset(&roots){return Ok(None);}
 Ok(Some(json!({"actualCompleteOriginalContextRoleReading":temp.meaning,"actualOriginalContextGraphSha256":pin["actualOriginalNativeGraphSha256"],"actualReopenedOriginalContextSourceRoots":refs,"actualOriginalContextReadingNotNewOwnerAssertion":true,"actualReadOnlySourceMeaningProjection":true,"actualContextualWorkGrant":work})))
}
/// A bounded read-only child of the *actual* accepted interrupted source.
/// The common source interpreter sees only the independently reopened
/// original reviewed source subset, with no copied pending Work, actions,
/// experience, owner assertions or later visual facts.
pub(super) fn interrupted_original_visual_child(s:&Interaction,text:&str,source:&str,roots:&BTreeSet<String>,context_pin:&Value,memory:u64)->Result<Option<Interaction>,String>{
 if !source.strip_prefix("transient:").is_some_and(|p|p.len()==64&&p.bytes().all(|b|b.is_ascii_hexdigit())){return Ok(None);}
 let Some(evidence)=s.evidence.conversational_original_source_projection(roots,memory/2)?else{return Ok(None);};
 let projected=if context_pin.is_object(){meaning_context::project_interrupted_original_context(s,context_pin,memory)?}else{None};
 let (discourse,context_roots)=if let Some((graph,roots))=projected{(json!({"sourceNativeSemanticMeaningContext":graph}),roots)}else{(json!({}),BTreeSet::new())};
 let extent=serialized_extent(&s.model)?.saturating_add(serialized_extent(&s.knowledge)?).saturating_add(serialized_extent(&discourse)?).saturating_mul(8);
 if extent>memory/2{return Ok(None);}
 let mut child=preview(s,text,memory,context_roots,Some(discourse))?;child.source=source.into();child.language="auto".into();child.evidence=evidence;child.acoustic_context_preview_roots.clear();
 let allowed=context_pin["actualOriginalAllowedContextSourceRoots"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let retired_visual=child.knowledge.bases.iter().flat_map(|f|f.sources.iter()).chain(child.knowledge.rules.iter().flat_map(|r|r.sources.iter())).filter(|v|v.starts_with("reviewed-")&&!roots.contains(*v)||(v.starts_with("transient:")||v.starts_with("acoustic-preview:"))&&!allowed.contains(v.as_str())).cloned().collect::<BTreeSet<_>>();
 if !retired_visual.is_empty(){child.knowledge.revise(&retired_visual,&BTreeSet::new(),vec![],vec![])?;}
 Ok(Some(child))
}
/// Host supplies the same current validated conversation context, not a
/// synthetic history reconstructed from the candidate. This never runs step().
pub(in crate::cognition) fn observe_candidate(q:&Value,text:&str,language:&str,model:&Value,work:u64,memory:u64,c:&AtomicBool)->Result<Value,String>{
 let ctx=&q["actualLiveContext"];if !ctx.is_object(){return Ok(Value::Null);}
 let source=format!("acoustic-preview:{}",digest("control.live-acoustic-preview",&json!([q["requestId"],q["conditionalPrefixObservation"]["actualOriginalAcceptedPcmPrefixSha256"]]))?);
 let mut request=json!({"text":text,"sourceId":source,"language":language,"model":model,"grant":{"memoryBytes":memory}});
 for key in ["knowledge","discourse"]{if let Some(v)=ctx.get(key).filter(|v|v.is_object()){request[key]=v.clone();}}
 let mut temp=open(&request,c)?;temp.acoustic_context_preview_project=ctx["actualProjectIdentity"].as_str().map(str::to_owned);temp.acoustic_context_preview_roots=ctx["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect();
 contextual(&temp,text,work,memory,c)
}
