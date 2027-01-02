//! Reuse independently assessed project competencies in ordinary natural
//! objectives. A transient host-revalidated catalog is never copied into
//! durable discourse. Interpret original named literals, run the shared
//! goal-backward planner, and execute only a completely bound pure graph.
use super::*;
use crate::cognition::{goal_workflow_adapter,goal_workflow_discovery,hybrid_workflow,native_skill};
fn words(s:&str)->Vec<String>{
 let mut out=String::new();let mut lower=false;
 for c in s.chars(){if lower&&c.is_uppercase(){out.push(' ');}out.push(if c.is_alphanumeric(){c.to_lowercase().next().unwrap_or(c)}else{' '});lower=c.is_lowercase();}
 out.split_whitespace().map(str::to_owned).collect()
}
fn leaf(p:&str)->String{p.rsplit('/').next().unwrap_or("").replace("~1","/").replace("~0","~")}
fn typed(v:&Value,s:&Value)->bool{native_skill::validate_observed_value(v,s,"ordinary-original-input").is_ok()}
/// A raw structured datum can be associated with a unique, actually consumed
/// direct input role of a standalone program. This is a source operand
/// hypothesis for the common planner, never an inferred external permission
/// or a claim that the selected computation satisfies the whole objective.
fn single_source_data_role(value:&Value,caps:&Value)->Option<String>{
 let mut roles=BTreeSet::<String>::new();
 for(_,cap)in caps.as_object().into_iter().flatten(){let body=&cap["body"];let Some([stage])=body["stages"].as_array().map(Vec::as_slice)else{continue;};if body["links"].as_array().is_none_or(|rows|!rows.is_empty()){continue;}
  let Some([path])=stage["sourceInputPaths"].as_array().map(Vec::as_slice)else{continue;};let Some(path)=path.as_str().and_then(|v|v.strip_prefix('/')).filter(|v|!v.is_empty()&&!v.contains('/'))else{continue;};let name=leaf(path);let Some(shape)=stage["inputShape"]["fields"].get(&name)else{continue;};if typed(value,shape){roles.insert(name);}
 }
 if roles.len()==1{roles.into_iter().next()}else{None}
}
/// Exact original user literal spans only. No positional guessing of
/// unnamed values, inferred defaults, historical source data or hidden inputs.
fn literal_at(text:&str,at:usize,shape:&Value)->Option<(Value,usize,usize)>{
 let mut tail=text.get(at..)?;let mut pos=at;
 let trim=tail.trim_start();pos+=tail.len()-trim.len();tail=trim;
 for sep in [" is "," are "," equals "," equal to "," of ",":","="]{
  let x=sep.trim();
  if tail.to_ascii_lowercase().starts_with(x)&&(x==":"||x=="="||tail[x.len()..].chars().next().is_some_and(char::is_whitespace)){
   pos+=x.len();tail=&tail[x.len()..];let trim=tail.trim_start();pos+=tail.len()-trim.len();tail=trim;break;
  }
 }
 if tail.is_empty()||tail.to_ascii_lowercase().starts_with("not "){return None;}
 let end=if tail.starts_with('[')||tail.starts_with('{')||tail.starts_with('"'){
  // serde boundary scan retains the exact original JSON value, including
  // nested arrays or records and quoted strings.
  let de=serde_json::Deserializer::from_str(tail);let mut stream=de.into_iter::<Value>();
  let v=stream.next()?.ok()?;let end=stream.byte_offset();if !typed(&v,shape){return None;}return Some((v,pos,pos+end));
 }else{
  tail.char_indices().take_while(|(_,c)|!c.is_whitespace()&&!matches!(c,','|';'|')'|'?'|'!')).last().map(|(i,c)|i+c.len_utf8()).unwrap_or(0)
 };
 if end==0{return None;}
 let raw=&tail[..end];let raw=raw.trim_end_matches('.');
 let value=serde_json::from_str::<Value>(raw).ok()?;
 typed(&value,shape).then_some((value,pos,pos+raw.len()))
}
pub(super) fn named_literals(text:&str,caps:&Value)->Result<(Value,Vec<Value>),String>{
 let mut candidates=BTreeMap::<String,Vec<(Value,usize,usize)>>::new();
 let structured=super::source_requested_operation::structured_literal_tail(text);
 let prefix=structured.as_ref().and_then(|(at,_)|text.get(..*at)).unwrap_or(text);let lower=prefix.to_ascii_lowercase();let mut direct_roles=BTreeSet::new();
 for(id,cap)in caps.as_object().into_iter().flatten(){
  native_skill::validate_capsule(cap)?;
  for stage in cap["body"]["stages"].as_array().into_iter().flatten(){for path in stage["sourceInputPaths"].as_array().into_iter().flatten().filter_map(Value::as_str){if let Some(role)=path.strip_prefix('/').and_then(|v|v.split('/').next()).filter(|v|!v.is_empty()){direct_roles.insert(leaf(role));}}}
  let typed_cap=goal_workflow_discovery::capability(id,cap)?;
  for p in typed_cap.inputs.into_iter().chain(typed_cap.input_records){
   let name=leaf(&p.path);if name.is_empty(){continue;}
   let phrases=BTreeSet::from([name.to_ascii_lowercase(),words(&name).join(" ")]);
   for phrase in phrases{
    if phrase.is_empty(){continue;}
    for(at,_)in lower.match_indices(&phrase){
     let end=at+phrase.len();
     if at>0&&lower[..at].chars().last().is_some_and(char::is_alphanumeric)||lower[end..].chars().next().is_some_and(char::is_alphanumeric){continue;}
     if lower[..at].split_whitespace().next_back().is_some_and(|w|matches!(w,"not"|"without"|"ignore")){continue;}
     if let Some((v,a,b))=literal_at(prefix,end,&p.shape){candidates.entry(name.clone()).or_default().push((v,a,b));}
    }
   }
  }
 }
 let mut values=serde_json::Map::new();let mut evidence=Vec::new();
 for(name,rows)in candidates{
  let first=&rows[0];if rows.iter().any(|r|r.0!=first.0){continue;}
  values.insert(name.clone(),first.0.clone());
  evidence.push(json!({"logicalRole":name,"originalByteSpan":{"start":first.1,"end":first.2},
      "originalLiteral":text.get(first.1..first.2),"valueSha256":asterion_store::persistence::hash(first.0.to_string().as_bytes()),
      "historicalValuesReused":false}));
 }
 if let Some((at,literal))=structured{
  let end=text.trim_end().len();let raw=text.get(at..end).ok_or("E_INTEGRITY: exact original structured input span")?;
  let mut fields=Vec::<(String,Value,Value,bool)>::new();
  if let Some(map)=literal.as_object(){
    if !map.keys().any(|key|direct_roles.contains(key)){
      if let Some(role)=single_source_data_role(&literal,caps){fields.push((role,literal.clone(),json!(""),true));}
    }
    if fields.is_empty(){for(key,value)in map{fields.push((key.clone(),value.clone(),json!(format!("/{}",key.replace('~',"~0").replace('/',"~1"))),false));}}
  }else if let Some(role)=single_source_data_role(&literal,caps){fields.push((role,literal.clone(),json!(""),true));}
  for(name,value,pointer,inferred)in fields{
    if values.get(&name).is_some_and(|prior|prior!=&value){return Err(format!("E_INPUT: conflicting independently supplied original values for {name}"));}
    values.insert(name.clone(),value.clone());
    evidence.push(json!({"logicalRole":name,"originalByteSpan":{"start":at,"end":end},"originalLiteral":raw,"actualOriginalStructuredLiteralPointer":pointer,"actualOriginalStructuredLiteralSha256":asterion_store::persistence::hash(raw.as_bytes()),"valueSha256":asterion_store::persistence::hash(value.to_string().as_bytes()),"actualUniqueDirectSourceOperandRoleHypothesis":inferred,"actualOwnerObjectiveMeaningNotEstablishedBySourceBinding":true,"historicalValuesReused":false,"externalEffectsAuthorized":false}));
  }
 }
 Ok((Value::Object(values),evidence))
}
pub(super) fn skills(s:&Interaction)->Value{
 let mut result=s.discourse["nativeComputationSkillCatalog"].as_object().cloned().unwrap_or_default();
 for(k,v)in s.project_competence_catalog["capsules"].as_object().into_iter().flatten(){
    if let Some(old)=result.get(k){if old["digest"]==v["digest"]{continue;}if let Some(pin)=v["digest"].as_str().filter(|v|v.len()==64&&v.bytes().all(|b|b.is_ascii_hexdigit())){
        // A newly reviewed project mechanism never silently replaces a
        // locally acquired mechanism just because its human name matches.
        let alias=format!("project:{k}:{pin}");result.insert(alias,v.clone());
    }}else{result.insert(k.clone(),v.clone());}
 }
 Value::Object(result)
}
fn relevant(text:&str,caps:&Value)->Result<bool,String>{
 let input=words(text).into_iter().collect::<BTreeSet<_>>();
 for(id,cap)in caps.as_object().into_iter().flatten(){
  let c=goal_workflow_discovery::capability(id,cap)?;
  // Retrieval from the retained native executable's independently
  // observed source vocabulary is only a reason to consider the common
  // objective planner; actual original role and constraint meanings are
  // reconstructed and reviewed there before any pure computation.
  for role in goal_workflow_discovery::acquired_role_transfer::retained_behavioral_output_role_candidates(cap){let label=words(&role).into_iter().filter(|w|w.len()>1&&!matches!(w.as_str(),"value"|"result"|"output")).collect::<BTreeSet<_>>();if !label.is_empty()&&label.is_subset(&input){return Ok(true);}}
  let title=words(&c.title).into_iter().collect::<BTreeSet<_>>();
  if title.iter().filter(|w|w.len()>2).any(|w|input.contains(w)){return Ok(true);}
  let purpose=words(&c.purpose).into_iter().filter(|w|w.len()>3&&!matches!(w.as_str(),"source"|"original"|"actual"|"native"|"project"|"workflow"|"create"|"build"|"derive"|"result"|"using"|"from"|"with"|"that"|"this")).collect::<BTreeSet<_>>();
  if purpose.intersection(&input).count()>=2{return Ok(true);}
  for p in &c.outputs{
   let terms=words(&leaf(&p.path));
   if terms.iter().filter(|w|w.len()>2&&!matches!(w.as_str(),"value"|"result"|"output")).any(|w|input.contains(w)){return Ok(true);}
  }
 }
 Ok(false)
}
/// Reconsider a genuine already interpreted read objective through the
/// same local executable competence planner, even when its vocabulary does
/// not match a hand-authored skill name. Pure source execution still needs
/// complete typed original meaning or an explicit exact review.
pub(super) fn read_objective(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.objective_analysis_authorized||!s.plan.is_null()||!compound::is_read_only(&s.meaning)&&!super::objective_executive::actual_read_objective(s){return Ok(false);}
 if skills(s).as_object().is_none_or(|v|v.is_empty()){return Ok(false);}
 autonomous_goal_dialogue::review_current_ununderstood(s,grant,cancel)
}
pub(super) fn begin(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<bool,String>{
 if !s.meaning.is_null()||!s.objective_analysis_authorized{return Ok(false);}
 let all=skills(s);
 if all.as_object().is_none_or(|m|m.is_empty())||!relevant(&s.text,&all)?{return Ok(false);}
 let (values,witnesses)=named_literals(&s.text,&all)?;
 let (observations,source_scopes)=autonomous_goal_dialogue::actual_original_observations(s)?;
 let profiles=goal_learning_profile::priors(s,&s.text,&observations,&all);
 let mut principle_checks=goal_learning_profile::principle_planning_priors(s,&observations,cancel)?;
 let before_learning=s.total_work;let principle_credibility=goal_learning_profile::record_principle_outcomes(s,&principle_checks,&observations,grant,cancel)?;
    if principle_credibility.as_array().is_some_and(|rows|!rows.is_empty()){goal_learning_profile::rebind_current_principle_scopes(s,&mut principle_checks,&observations)?;}
 let mut strategy_grant=grant.clone();strategy_grant["work"]=json!(grant["work"].as_u64().unwrap_or(0).saturating_sub(s.total_work.saturating_sub(before_learning)));
 let strategy_checks=goal_learning_profile::strategy_priors(s,&observations,&all,&strategy_grant,cancel);
 let mut planning_grant=grant.clone();let consumed=s.total_work.saturating_sub(before_learning);planning_grant["work"]=json!(grant["work"].as_u64().unwrap_or(0).saturating_sub(consumed));planning_grant["steps"]=json!(grant["steps"].as_u64().unwrap_or(u64::MAX).saturating_sub(consumed));
 let mut q=json!({"objective":s.text,"skills":all,"catalog":s.integration_catalog,"actualCurrentRetainedProjectCapabilityPins":s.project_competence_catalog["capsulePins"],"sourceObservations":observations,"sourceScopes":source_scopes,"grant":planning_grant,"priorStrategyPlanningChecks":strategy_checks,"actualContinualExperienceMemory":super::continual_memory::snapshot(s)});
 if values.as_object().is_some_and(|m|!m.is_empty()){
  q["publicInputs"]=values;q["publicInputsDeclared"]=json!(true);
 }
 let mut result=goal_workflow_adapter::discover_with_source_profiles(&q,cancel,true,&profiles)?;
 let draft=result.get("draft").or_else(||result.get("goalBackwardDraft")).or_else(||result["nativeObjectivePlan"].get("goalBackwardDraft")).cloned().unwrap_or(Value::Null);
 let body=&draft["body"];
 if super::ordinary_goal_outcome::same_observed_error(s,&draft)?{return Ok(false);}
 if !body["nodes"].as_array().into_iter().flatten().any(|n|n["capabilityId"].as_str().is_some_and(|id|id.starts_with("project:"))){return Ok(false);}
 // Source-backed discovery deliberately stops at an exact sealed draft.
 // Ordinary language may already have established a completely bound pure
 // graph. Revalidate every original source pointer and owner literal via
 // the existing compiler rather than returning an erroneous unresolved
 // answer for the very same source-backed qualified project competence.
 if result["state"]!="hybrid-workflow-constructed"&&autonomous_goal_dialogue::original_permitted_pure_plan(&draft){
  result=goal_workflow_adapter::compile_reviewed_goal(&q,&draft,cancel)?;
 }
 if result["state"]!="hybrid-workflow-constructed"&&autonomous_goal_dialogue::semantic_pure_candidate(&draft)&&autonomous_goal_dialogue::review_current_ununderstood(s,grant,cancel)?{return Ok(true);}
 let selected=body["selectedGoal"].clone();
 let mut binding=autonomous_goal_dialogue::project_binding(s,&draft);
 binding["project"]=s.project_competence_catalog["project"].clone();binding["originalFreshInputWitnesses"]=json!(witnesses);
 binding["actualPriorCompetenceQualificationReused"]=json!(true);
 let mut operands=body["inputBindings"].as_array().into_iter().flatten().filter_map(|b|b["source"]["sourceId"].as_str()).map(str::to_owned).collect::<BTreeSet<_>>();
 operands.extend(binding["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));operands.insert(s.source.clone());
 s.meaning=json!({"act":"project-learned-competence-goal","composition":"source-qualified-native-project-goal/1","utteranceSource":s.source,
     "selectedGoal":selected,"operandSources":operands,"hostAuthorityGranted":false});
 if result["state"]!="hybrid-workflow-constructed"{
  let missing=body["missingEvidence"].as_array().into_iter().flatten().filter_map(|m|m["acquisitionObjective"].as_str()).collect::<Vec<_>>();
  s.answers=json!({"status":"project-competence-original-goal-unresolved","actualNativeGoalPlan":result,"sourcePrinciplePlanningChecks":principle_checks,"retainedPrincipleCredibility":principle_credibility,"sourceStrategyPlanningChecks":strategy_checks,"projectCompetenceBinding":binding,"externalEffectsAuthorized":false});
  s.responses.push(json!({"text":if missing.is_empty(){"I found a previously qualified project competence relevant to this objective, but the original typed source or constraint correspondence still needs review. No execution or new permission was inferred.".to_owned()}else{format!("I can reuse the project's previously qualified computation for this objective, but these original inputs are still missing: {}",missing.join("; "))}}));
  s.phase="done".into();s.pending=None;s.blocker=Value::Null;return Ok(true);
 }
 let def=&result["definition"];
 if !def["body"]["nodes"].as_array().is_some_and(|nodes|!nodes.is_empty()&&nodes.iter().all(|n|n["kind"]=="native")){
  return Err("E_SCOPE: ordinary learned computation can only run closed pure native graphs".into());
 }
 let request=format!("project-competence-{}",&digest("control.project-competence.goal-run",&json!([s.source,def["digest"]]))?[..32]);
 let start=hybrid_workflow::start(&json!({"definition":def,"requestId":request,"grant":grant}),cancel)?;
 let profile=goal_learning_profile::candidate(s,&draft,&s.text,&s.source,&observations)?;
 s.answers=json!({"status":"project-competence-native-goal-running","selectedGoal":selected,"selectedOriginalGoalScopes":body["selectedOriginalGoalScopes"],"actualMultiGoalOriginalInterpretationEstablished":body["actualMultiGoalOriginalInterpretationEstablished"],"projectCompetenceBinding":binding,
   "actualGoalDraftDigest":draft["digest"],"valueFreeGoalProfileCandidate":profile,"externalEffectsAuthorized":false});
 s.pending=Some(start["checkpoint"].clone());s.phase="project-competence-workflow".into();s.blocker=Value::Null;Ok(true)
}
/// A native closed graph with several original requested outputs must
/// deliver and retain each separately. Runtime completion of the graph is
/// not independent qualification or proof of a missed/ambiguous objective.
fn complete_original_goal_scopes(s:&mut Interaction,cursor:&Value,child:&Value,grant:&Value,c:&AtomicBool)->Result<bool,String>{
 let Some(scopes)=s.answers["selectedOriginalGoalScopes"].as_array().filter(|v|v.len()>1).cloned()else{return Ok(false);};
 let profile=&s.answers["valueFreeGoalProfileCandidate"]["body"];
 let original=profile["originalObjective"].as_str().ok_or("E_INTEGRITY: original multi-goal objective")?.to_owned();
 let source=profile["originalSource"].as_str().ok_or("E_INTEGRITY: original multi-goal source")?.to_owned();
 let qualified=s.answers["actualMultiGoalOriginalInterpretationEstablished"]==true||s.answers["actualExactSemanticIntentConfirmation"]==true;
 let mut rows=Vec::new();let mut outputs=Vec::new();let mut responses=Vec::new();let mut seen=BTreeSet::new();
 let scope_work=grant["work"].as_u64().unwrap_or(0)/scopes.len().max(1)as u64;
 let mut comparisons=Vec::new();
 for selected in scopes{
    let scope=&selected["actualOriginalScope"];let id=scope["scopeId"].as_str().ok_or("E_INTEGRITY: original goal scope identity")?;
    if !seen.insert(id.to_owned()){return Err("E_INTEGRITY: duplicate original goal scope".into());}
    let a=scope["originalSpan"][0].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_INTEGRITY: original multi-goal start")?;
    let b=scope["originalSpan"][1].as_u64().and_then(|n|usize::try_from(n).ok()).ok_or("E_INTEGRITY: original multi-goal end")?;
    let raw=original.get(a..b).filter(|v|!v.is_empty()).ok_or("E_INTEGRITY: exact original goal scope text")?;
    let clause_pin=asterion_store::persistence::hash(raw.as_bytes());
    if scope["originalClause"]!=raw||scope["originalClauseSha256"]!=clause_pin{return Err("E_INTEGRITY: original multi-goal source changed".into());}
    let node=selected["node"].as_str().ok_or("E_INTEGRITY: original goal node")?;let path=selected["outputPath"].as_str().ok_or("E_INTEGRITY: original goal output path")?;
    let observed=child["outputs"].get(node);
    let output=observed.and_then(|v|v.pointer(path));
    let receipts=child["receipts"].as_array().into_iter().flatten().filter(|r|r["node"]==node&&r["kind"]=="native").collect::<Vec<_>>();
    let exact=match(observed,output,receipts.as_slice()){
       (Some(value),Some(output),[receipt])=>receipt["outputDigest"]==digest("control.hybrid-workflow.node-output",value)?&&crate::cognition::native_skill::validate_observed_value(output,&selected["shape"],path).is_ok(),
       _=>false
    };
    let mut pins=if exact{vec![digest("control.actual-original-multi-goal-output",&json!([scope,selected,receipts[0],output,child["workflowDigest"]]))?]}else{vec![]};
    let mut contrary=false;
    if exact&&scope_work>0{
        let mut local=grant.clone();local["work"]=json!(scope_work);local["steps"]=json!(scope_work);
        if let Ok(witness)=super::ordinary_goal_outcome::observe_selected_goal_scope(s,cursor,child,output.unwrap(),&selected,&local,c){
            if witness.is_object(){
                let e=&witness["originalEvidenceReceipt"];
                contrary=e["actualOriginalWorkflowDigest"]==child["workflowDigest"]&&e["actualContraryOriginalOutcomeEvidence"]==true&&e["actualOriginalObservedOutcomeComparisons"].as_array().is_some_and(|rows|rows.iter().any(|r|r["actualNativeTerminalOutputObserved"]==true&&r["actualOutcomeMatched"]==false));
                s.total_work=s.total_work.saturating_add(e["actualNativeComparisonTraversalWork"].as_u64().unwrap_or(0).min(scope_work));
                if let Some(pin)=witness["witnessDigest"].as_str(){pins.push(pin.to_owned());}comparisons.push(witness);
            }
        }
        if c.load(Ordering::Acquire){return Err("E_CANCELLED: current original multiple-output source comparison".into());}
    }
    let state=if contrary{"conflicting"}else if exact&&qualified{"fulfilled"}else if exact{"conditional"}else{"unresolved"};
    rows.push(json!({"originalSpan":[a,b],"originalClauseSha256":clause_pin,"nativeMeaningDigest":digest("control.original-multi-goal-scope-meaning",&json!([scope,selected["selectionWitness"]]))?,"state":state,"originalEvidenceDigests":pins,"actualExactNativeOutputObserved":exact,"actualOriginalScopeMeaningEstablished":qualified}));
    if exact{let value=output.unwrap();outputs.push(json!({"originalScope":scope,"node":node,"outputPath":path,"actualTypedOutput":value,"actualSourceRelativeComputation":true}));
        responses.push(json!({"text":format!("{raw}: {value}{}",if contrary{" (a separately selected original record contradicts this result; it remains unresolved)"}else{""}),"basis":"exact-original-native-goal-scope-output"}));
    }else{responses.push(json!({"text":format!("The requested result for {raw} is not established by the actual native graph output."),"basis":"unresolved-original-native-goal-output"}));}
 }
 let complete=!rows.is_empty()&&rows.iter().all(|r|r["state"]=="fulfilled");
 let ledger=json!({"schema":"asterion.control.native-original-source-obligation-outcomes/1","actualOriginalObjectiveSource":source,"actualOriginalObjectiveSha256":asterion_store::persistence::hash(original.as_bytes()),"actualOriginalSourceObligationOutcomes":rows,"actualAllOriginalSourceObligationsFulfilled":complete,"actualIndependentObjectiveQualificationEstablished":false,"externalEffectsAuthorized":false});
 s.answers["status"]=json!(if complete{"project-competence-native-multiple-goal-outputs-completed"}else{"project-competence-native-multiple-goal-outputs-partial"});
 s.answers["actualRequestedOutput"]=json!(outputs);s.answers["actualNativeGraphExecution"]=child.clone();
 if source==s.source&&original==s.text{s.answers["actualOriginalSourceObligationOutcomeLedger"]=ledger;}else{s.answers["actualRetainedOriginalMultiGoalOutcomeLedger"]=ledger;}
 s.answers["actualIndependentWholeGoalComparisonRequired"]=json!(true);
 if !comparisons.is_empty(){let mut retained=s.answers["actualOrdinarySourceOutcomeWitnesses"].as_array().cloned().unwrap_or_default();for comparison in comparisons{if !retained.iter().any(|v|v["witnessDigest"]==comparison["witnessDigest"]){retained.push(comparison);}}s.answers["actualOrdinarySourceOutcomeWitnesses"]=json!(retained);}

 match goal_learning_profile::record_strategy(s,child){Ok(profile)if !profile.is_null()=>s.answers["actualValueFreeStrategyExperience"]=profile,Err(error)=>s.answers["strategyExperienceLearningDeferred"]=json!({"actualDiagnostic":error,"profileRetained":false}),_=>{}}
 s.responses.extend(responses);s.phase="done".into();s.pending=None;s.blocker=Value::Null;Ok(true)
}

/// A source-scoped owner-retained successor can replace the exact failed
/// incumbent only where its independently assessed improvement is the
/// actual one recorded by the live host catalog. Shape similarity alone
/// never authorizes speculative recovery.
fn current_recovery_successor(s:&Interaction,failed:&Value)->Option<(Value,Value,Value)>{
 let old=failed["actualNativeBlocker"]["skillDigest"].as_str()?;let mut found=Vec::new();
 for desc in s.project_competence_catalog["descriptors"].as_array().into_iter().flatten(){
  if desc["artifactKind"]!="native-computation"||desc["currentProjectScoped"]!=true||desc["externalEffectsAuthorized"]!=false||
     desc["exactImprovedIncumbentCapsuleDigest"]!=old||desc["actualFreshIndependentPredecessorImprovement"]!=true||
     desc["freshIncumbentCompetitionDisposition"]!="replace-exact-incumbent-after-owner-review"||
     desc["actualFreshIncumbentCompetitionReceiptPin"].as_str().is_none_or(|p|p.len()!=64||!p.bytes().all(|b|b.is_ascii_hexdigit())){continue;}
  let Some(alias)=desc["alias"].as_str()else{continue;};
  let Some(cap)=s.project_competence_catalog["capsules"].get(format!("project:{alias}"))else{continue;};
  if cap["digest"]!=desc["artifactDigest"]||native_skill::validate_capsule(cap).is_err(){continue;}
  let identity=&desc["sourceWorkIdentity"];let Some(pin)=s.project_competence_catalog["capsulePins"].as_array().into_iter().flatten().find(|p|*p==identity&&p["artifactDigest"]==cap["digest"])else{continue;};
  if pin["sourceDependencies"].as_array().is_none_or(|a|a.is_empty()){continue;}
  let proof=json!({"schema":"asterion.control.current-qualified-incumbent-recovery-binding/1","exactCurrentOwnerRetainedSourceScope":true,
    "actualFreshIndependentPredecessorImprovement":true,"exactPredecessorCapsuleDigest":old,"exactCurrentSuccessorCapsuleDigest":cap["digest"],
    "exactCurrentRetainedWorkPin":pin,"actualFreshIncumbentCompetitionReceiptPin":desc["actualFreshIncumbentCompetitionReceiptPin"],"externalEffectsAuthorized":false});
  found.push((cap.clone(),pin.clone(),proof));
 }
 if found.len()==1{found.pop()}else{None}
}
fn remember_recovery_binding(s:&mut Interaction,cap:&Value,pin:&Value,recovery:&Value,definition_digest:&Value)->Result<(),String>{
 goal_learning_profile::revise_after_pure_recovery(s,recovery,cap,pin,definition_digest)?;
 let mut pins=s.answers["projectCompetenceBinding"]["selectedProjectCapsulePins"].as_array().cloned().unwrap_or_default();if !pins.contains(pin){pins.push(pin.clone());}
 let mut roots=s.answers["projectCompetenceBinding"]["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 roots.extend(pin["sourceDependencies"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned));
 s.answers["projectCompetenceBinding"]["selectedProjectCapsulePins"]=json!(pins);s.answers["projectCompetenceBinding"]["sourceDependencies"]=json!(roots);
 let mut operands=s.meaning["operandSources"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();
 operands.extend(roots);s.meaning["operandSources"]=json!(operands);
 let mut history=s.answers["actualPureRecoveryHistory"].as_array().cloned().unwrap_or_default();history.push(recovery.clone());s.answers["actualPureRecoveryHistory"]=json!(history);
 s.answers["status"]=json!("project-competence-native-goal-recovering");Ok(())
}
pub(super) fn advance(s:&mut Interaction,grant:&Value,cancel:&AtomicBool)->Result<(),String>{
 let cursor=s.pending.as_ref().ok_or("E_CONTINUATION: exact project competence graph cursor")?.clone();
 let before=cursor["body"]["totalNativeWork"].as_u64().unwrap_or(0);
 let memory=grant["memoryBytes"].as_u64().unwrap_or(64<<20);let held=crate::cognition::engineering::serialized_resident_bytes(s)?.saturating_mul(2);
 let Some(available)=memory.checked_sub(held).filter(|m|*m>0)else{s.blocker=json!({"kind":"memory","minimumMemoryBytes":held.saturating_add(1)});return Ok(());};
 let work=grant["work"].as_u64().unwrap_or(10000).max(1);
 let child=hybrid_workflow::advance(&json!({"checkpoint":cursor,"grant":{"memoryBytes":available,"steps":work,"work":work}}),cancel)?;
 match child["state"].as_str(){
  Some("suspended")=>{
   let after=child["checkpoint"]["body"]["totalNativeWork"].as_u64().unwrap_or(before);
   let used=after.saturating_sub(before);if used>work{return Err("E_RESOURCE: project learned graph exceeded original work grant".into());}
   experience(s,"integration.project-competence-goal",used,None,Value::Null);
   s.pending=Some(child["checkpoint"].clone());s.blocker=child["blocker"].clone();
   crate::cognition::engineering::include_parent_memory(&mut s.blocker,held);
  }
  Some("completed")=>{
   let used=child["totalNativeWork"].as_u64().unwrap_or(before).saturating_sub(before);
   if used>work{return Err("E_RESOURCE: project learned graph exceeded original work grant".into());}
   experience(s,"integration.project-competence-goal",used,Some(true),Value::Null);
   if complete_original_goal_scopes(s,&cursor,&child,&json!({"memoryBytes":available,"work":work.saturating_sub(used),"steps":work.saturating_sub(used)}),cancel)?{return Ok(());}
   let target=&s.answers["selectedGoal"];let node=target["node"].as_str().ok_or("E_INTEGRITY: original selected project output node")?;
   let ptr=target["outputPath"].as_str().ok_or("E_INTEGRITY: original selected project output path")?;
   let output=child["outputs"].get(node).and_then(|v|v.pointer(ptr)).ok_or("E_EVIDENCE: actual desired project computation output absent")?.clone();
   match super::ordinary_goal_outcome::observe(s,&cursor,&child,Some(&output),&json!({"memoryBytes":available,"work":work.saturating_sub(used),"steps":work.saturating_sub(used)}),cancel){Ok(row)if !row.is_null()=>{let mut witnessed=s.answers["actualOrdinarySourceOutcomeWitnesses"].as_array().cloned().unwrap_or_default();if !witnessed.iter().any(|r|r["witnessDigest"]==row["witnessDigest"]){witnessed.push(row.clone());}s.answers["actualOrdinarySourceOutcomeWitnesses"]=json!(witnessed);s.answers["actualOrdinarySourceOutcomeWitness"]=row;},Err(error)=>s.answers["ordinarySourceOutcomeLearningDeferred"]=json!({"actualDiagnostic":error,"qualifiedOutcomeEstablished":false}),_=>{}}
   if let Err(error)=goal_learning_profile::record(s,&child,&output){s.answers["executionProfileLearningDeferred"]=json!({"actualDiagnostic":error,"profileRetained":false});}
   match goal_learning_profile::record_strategy(s,&child){Ok(profile)if !profile.is_null()=>s.answers["actualValueFreeStrategyExperience"]=profile,Err(error)=>s.answers["strategyExperienceLearningDeferred"]=json!({"actualDiagnostic":error,"profileRetained":false}),_=>{}}
   let comparison=&s.answers["actualOrdinarySourceOutcomeWitness"]["originalEvidenceReceipt"];let contrary=comparison["actualOriginalWorkflowDigest"]==child["workflowDigest"]&&comparison["actualContraryOriginalOutcomeEvidence"]==true&&comparison["actualOriginalObservedOutcomeComparisons"].as_array().is_some_and(|rows|rows.iter().any(|r|r["actualNativeTerminalOutputObserved"]==true&&r["actualOutcomeMatched"]==false));s.answers["status"]=json!(if contrary{"project-competence-native-goal-source-outcome-contradiction"}else if s.meaning["act"]=="source-grounded-native-goal"{"source-grounded-native-goal-completed"}else{"project-competence-native-goal-completed"});if contrary{s.answers["actualObjectiveFulfillmentEstablished"]=json!(false);let _=autonomous_goal_dialogue::remember_observed_outcome_error(s);}s.answers["actualRequestedOutput"]=output.clone();s.answers["actualNativeGraphExecution"]=child;
   let text=output.to_string();let display=text.chars().take(12000).collect::<String>();
   s.responses.push(json!({"text":if contrary{format!("The computation produced {display}, but a separately selected original record with the same input roles contradicts that result. I have retained the exact discrepancy for correction; the requested objective is not established.")}else{format!("{}{}",display,if text.chars().count()>12000{" … (complete typed result retained in the execution receipt)"}else{""})}}));
   s.phase="done".into();s.pending=None;s.blocker=Value::Null;
  }
  Some("blocked")=>{
   let failed_work=child["actualNativeBlocker"]["stepsThisGrant"].as_u64().unwrap_or(0);
   if failed_work>work{return Err("E_RESOURCE: actual failed project computation exceeded original grant".into());}
   experience(s,"integration.project-competence-goal",failed_work,Some(false),child.clone());
   match super::ordinary_goal_outcome::observe(s,&cursor,&child,None,&json!({"memoryBytes":available,"work":work.saturating_sub(failed_work),"steps":work.saturating_sub(failed_work)}),cancel){Ok(row)if !row.is_null()=>{let mut witnessed=s.answers["actualOrdinarySourceOutcomeWitnesses"].as_array().cloned().unwrap_or_default();if !witnessed.iter().any(|r|r["witnessDigest"]==row["witnessDigest"]){witnessed.push(row.clone());}s.answers["actualOrdinarySourceOutcomeWitnesses"]=json!(witnessed);s.answers["actualOrdinarySourceOutcomeWitness"]=row;},Err(error)=>s.answers["ordinarySourceOutcomeLearningDeferred"]=json!({"actualDiagnostic":error,"qualifiedOutcomeEstablished":false}),_=>{}}
   match goal_learning_profile::record_strategy(s,&child){Ok(profile)if !profile.is_null()=>s.answers["actualValueFreeStrategyExperience"]=profile,Err(error)=>s.answers["strategyExperienceLearningDeferred"]=json!({"actualDiagnostic":error,"profileRetained":false}),_=>{}}
   if let Some((cap,pin,authority))=current_recovery_successor(s,&child){
    match hybrid_workflow::recover_original_pure_graph(&cursor,&child,&cap,&authority,&json!({"memoryBytes":available,"work":work}),cancel){
     Ok(Some(recovered))=>{
      let recovery=&recovered["actualPureRecovery"];let checkpoint=&recovered["checkpoint"];
      remember_recovery_binding(s,&cap,&pin,recovery,&checkpoint["body"]["definition"]["digest"])?;
      s.pending=Some(checkpoint.clone());s.blocker=Value::Null;return Ok(());
     },Ok(None)=>{},Err(e)if e.starts_with("E_RESOURCE")=>{s.answers["pureRecoveryDeferred"]=json!({"actualDiagnostic":e,"externalEffectsAuthorized":false});},Err(e)=>return Err(e)
    }
   }
   let remembered=autonomous_goal_dialogue::remember_observed_outcome_error(s).unwrap_or(false)||autonomous_goal_dialogue::remember_actual_blocked_goal(s,&child).is_ok();
   let remaining=work.saturating_sub(failed_work);
   if remembered&&remaining>0&&autonomous_goal_dialogue::retry_original_pure(s,&json!({"memoryBytes":available,"work":remaining,"steps":remaining}),cancel)?{return Ok(());}
   s.answers["status"]=json!("project-competence-native-goal-blocked");s.answers["actualNativeGraphExecution"]=child;s.answers["actualOriginalGoalRecoveryRetained"]=json!(remembered);
   s.responses.push(json!({"text":if remembered{"The retained project computation could not complete with these inputs. I kept its actual blocker and original objective. Add corrected evidence or an independently qualified replacement and say ‘continue the objective’; I will replan rather than repeat the same failed inputs."}else{"The retained project computation could not complete with these inputs. Its actual blocker is available; provide the corrected original input or independently qualified replacement before trying again."}}));
   s.phase="done".into();s.pending=None;s.blocker=Value::Null;
  }
  _=>return Err("E_SCOPE: project learned graph attempted an unreviewed external mechanism".into())
 }Ok(())
}
