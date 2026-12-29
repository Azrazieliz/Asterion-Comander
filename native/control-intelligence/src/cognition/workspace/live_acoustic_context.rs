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
fn preview(s:&Interaction,text:&str,memory:u64,roots:BTreeSet<String>)->Result<Interaction,String>{
 let source=format!("acoustic-preview:{}",digest("control.live-conditional-acoustic-candidate",&json!([s.source,text]))?);
 let id=digest("control.live-conditional-acoustic-objective",&json!([source,s.id]))?;
 Ok(Interaction{schema:SCHEMA.into(),id,text:text.into(),language:original_comparison_language(s),source,model:s.model.clone(),
  knowledge:s.knowledge.clone(),operators:vec![],phase:"parse-native".into(),discourse:s.discourse.clone(),source_text_origin_offset:0,executive:None,
  project_intent_continuity:Value::Null,project_competence_catalog:Value::Null,compound:Value::Null,learning:adaptation::Learning::default(),
  context_feedback_parent:None,context_learning_receipt:Value::Null,paraphrase_receipt:Value::Null,paraphrase_parent:None,
  objective_catalog:Value::Null,integration_catalog:Value::Null,objective_analysis_authorized:false,objective_analysis:Value::Null,objective_parent:None,
  pending:None,meaning:Value::Null,interpretations:Value::Null,answers:Value::Null,response_meanings:vec![],response_index:0,responses:vec![],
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
pub(super) fn contextual_with_projection(s:&Interaction,text:&str,work:u64,memory:u64,context:&ProjectionContext,c:&AtomicBool)->Result<Value,String>{
 if work==0||text.trim().is_empty(){return Ok(json!({"actualWork":0,"complete":false,"signatures":[]}));}
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: acoustic contextual reading".into());}
 let mut remaining=work;let mut meanings=BTreeSet::<String>::new();let mut complete=false;let mut contextual_complete=false;let mut context_deferred=context.deferred;let root_count=context.roots.len();
 // A large visual/engineering session must not disable independent direct
 // linguistic meaning. Its exact source-context extent/roots are evaluated
 // once per actual final source, not for each acoustic alternative.
 if !context.roots.is_empty(){
  let mut temp=preview(s,text,memory,context.roots.clone())?;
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
  let q=json!({"model":s.model,"text":text,"language":original_comparison_language(s),"grant":{"work":remaining,"memoryBytes":memory/2},"compoundComprehension":false});
  match language::parse(&q,c){Ok(parsed)=>{
   let actual=parsed["progress"]["grantWork"].as_u64().unwrap_or(0);if actual>remaining{return Err("E_RESOURCE: acoustic alternative parse grant".into());}remaining-=actual;
   let readings=parsed["interpretations"].as_array().map(Vec::as_slice).unwrap_or(&[]);complete=parsed["completeSearch"]==true&&!readings.is_empty();
   for row in readings{if row["surfaceReplayed"]==true{if let Some(v)=signature(&row["meaning"]){meanings.insert(v.to_string());continue;}}complete=false;}
  },Err(e) if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{}}
 }
 Ok(json!({"complete":complete&&!meanings.is_empty()&&!context_deferred,"signatures":meanings.into_iter().filter_map(|v|serde_json::from_str::<Value>(&v).ok()).collect::<Vec<_>>(),"actualWork":work-remaining,"actualCurrentContextRoots":root_count,"actualContextRoleMeaningComplete":contextual_complete,"actualContextComparisonDeferred":context_deferred,"actualReadOnlySemanticProjectionWithoutCurrentRasterOrWorkClone":true,"candidateTextRetained":false}))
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
