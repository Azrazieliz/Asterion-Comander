//! Native tool intelligence over live, source-pinned capability descriptions.
//! The planner owns no bearer, endpoint selection, credential or effect grant.
#[path="integration_multilingual.rs"] mod integration_multilingual;
use serde_json::{json,Value};use std::collections::{BTreeMap,BTreeSet};use std::sync::atomic::{AtomicBool,Ordering};
fn hash(v:&Value)->Result<String,String>{Ok(asterion_store::persistence::hash(&serde_json::to_vec(v).map_err(|e|e.to_string())?))}
fn catalog(c:&Value)->Result<&Vec<Value>,String>{
 if c["schema"]!="asterion.control.integration-catalog/1"||c["externalEffectsAuthorized"]!=false||c["catalogDoesNotAuthorizeExecution"]!=true{return Err("E_SCOPE: descriptive integration catalog required".into());}
 let mut body=c.clone();let pin=body.as_object_mut().and_then(|v|v.remove("catalogRevision")).ok_or("E_EVIDENCE: original catalog revision")?;
 if pin!=hash(&body)?{return Err("E_EVIDENCE: integration catalog identity changed".into());}
 let rows=c["descriptors"].as_array().ok_or("E_TYPE: integration descriptors")?;let mut ids=BTreeSet::new();
 for row in rows{
  let id=row["id"].as_str().filter(|v|!v.is_empty()).ok_or("E_TYPE: capability identity")?;
  if !ids.insert(id)||row["externalEffectsAuthorized"]!=false||!matches!(row["access"].as_str(),Some("local-read"|"public-source-read"|"reviewed-action")){return Err("E_SCOPE: capability description not admitted".into());}
  let mut d=row.clone();let revision=d.as_object_mut().and_then(|v|v.remove("revision")).ok_or("E_EVIDENCE: service contract revision")?;
  if revision!=hash(&d)?{return Err("E_EVIDENCE: live service contract changed".into());}
 }Ok(rows)
}
/// Combine an actually observed worker registry with independently
/// advertised, currently approved signer-bound connector actions. Legacy
/// connectors expose only action and intent, so never invent their payload.
pub(crate) fn compose_catalog(q:&Value)->Result<Value,String>{
 let mut rows=vec![];let mut delegated=vec![];let mut worker_revision=Value::Null;
 if !q["worker"].is_null(){rows.extend(catalog(&q["worker"])?.clone());delegated=q["worker"]["delegated"].as_array().cloned().unwrap_or_default();worker_revision=q["worker"]["catalogRevision"].clone();}
 let mut ids=rows.iter().filter_map(|r|r["id"].as_str().map(str::to_owned)).collect::<BTreeSet<_>>();
 for partner in q["partners"].as_array().into_iter().flatten(){
  if partner["ownerApproved"]!=true{continue;}
  let package=partner["package"].as_str().filter(|v|!v.is_empty()&&v.chars().all(|c|c.is_ascii_alphanumeric()||c=='.'||c=='_')).ok_or("E_TYPE: partner package")?;
  let version=partner["authorityRevision"].as_str().filter(|v|v.len()==64&&v.bytes().all(|c|c.is_ascii_hexdigit())).ok_or("E_EVIDENCE: current signed partner authority")?;
  let name=partner["name"].as_str().unwrap_or(package);
  for action in partner["actions"].as_array().into_iter().flatten(){
   let a=action["name"].as_str().filter(|v|!v.is_empty()&&v.chars().all(|c|c.is_ascii_alphanumeric()||matches!(c,'.'|'_'|'-'))).ok_or("E_TYPE: advertised connector action")?;
   let intent=action["intent"].as_str().ok_or("E_TYPE: advertised connector intent")?;
   let key=format!("partner:{package}:{a}");if !ids.insert(key.clone()){return Err("E_EVIDENCE: ambiguous connector action".into());}
   let mut row=json!({"id":key,"provider":"signed-android-partner","partner":package,"action":a,"authorityRevision":version,"category":"connectors","title":format!("{name} {}",a.replace(['_','-','.']," ")),
    "description":format!("Advertised action {a} from {name}; declared intent {intent}; module {}. Exact owner-supplied payload and existing single-use review are required.",action["module"].as_str().unwrap_or("not declared")),
    "access":"reviewed-action","inputSchema":{"type":"object","properties":{"payload":{"type":"object"}},"required":["payload"],"additionalProperties":false},
    "argumentRoles":{"payload":"original-json-object"},"availableMechanism":true,"externalEffectsAuthorized":false,"independentlyQualified":false});
   if let Some(contract)=action.get("typed_contract"){
    super::partner_tool_intelligence::validate_contract(contract)?;
    row["inputSchema"]=json!({"type":"object","properties":{"payload":contract["input"]},"required":["payload"],"additionalProperties":false});
    row["declaredOutputSchema"]=contract["output"].clone();
    row["typedContract"]=contract.clone();
    row["typedContractDigest"]=json!(hash(contract)?);
    row["declaredEffectClass"]=contract["effect_class"].clone();
    row["typedResultIsProviderReportOnly"]=json!(true);
    row["externalEffectsAuthorized"]=json!(false);
   }
   row["revision"]=json!(hash(&row)?);rows.push(row);
  }
 }
 if rows.is_empty(){return Ok(json!({"state":"unavailable","externalEffectsAuthorized":false}));}
 let mut body=json!({"schema":"asterion.control.integration-catalog/1","provider":"phone-control-host","workerCatalogRevision":worker_revision,"descriptors":rows,"delegated":delegated,"externalEffectsAuthorized":false,"catalogDoesNotAuthorizeExecution":true});
 body["catalogRevision"]=json!(hash(&body)?);Ok(body)
}
fn source_urls(text:&str)->Vec<String>{
 let mut urls=vec![];for raw in text.split_whitespace(){let p=raw.trim_matches(['"','\'','(',')','[',']','<','>']).trim_end_matches([',',';']);let p=p.trim_end_matches(['.','!','?']);if p.starts_with("https://")&&p.len()>=8&&p.len()<=2048&&!urls.iter().any(|u|u==p){urls.push(p.to_owned());}}urls
}
fn explicit_skill(text:&str)->Option<String>{
 let mut seen=BTreeSet::new();
 for raw in text.split_whitespace(){let v=raw.trim_matches(['"','\'','(',')',',','.',';','!','?']);if v.contains(':')&&v.len()>=4&&v.len()<=72&&v.chars().next().is_some_and(|c|c.is_ascii_lowercase())&&v.chars().all(|c|c.is_ascii_lowercase()||c.is_ascii_digit()||matches!(c,'_'|':'|'-')){seen.insert(v.to_owned());}}
 if seen.len()==1{seen.into_iter().next()}else{None}
}
fn bind(row:&Value,text:&str)->(Value,Vec<String>){
 let mut fields=BTreeMap::new();let mut missing=vec![];let urls=source_urls(text);
 let required=row["inputSchema"]["required"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
 let props=row["inputSchema"]["properties"].as_object();
 for (name,property) in props.into_iter().flatten(){
  let role=row["argumentRoles"][name].as_str().unwrap_or("");
  let value=match role{
   "original-public-url" if urls.len()==1=>Some(json!(urls[0])),
   "original-public-urls" if !urls.is_empty()&&urls.len()<=property["maxItems"].as_u64().unwrap_or(4)as usize=>Some(json!(urls)),
   "exact-skill-identity"=>explicit_skill(text).map(|id|json!(id)),
   "original-user-objective"=>Some(json!(text)),
   "original-json-object"=>text.find('{').and_then(|at|serde_json::from_str::<Value>(text[at..].trim_end_matches(['.','!']).trim()).ok()).filter(Value::is_object),
   _=>None,
  };
  if let Some(value)=value{fields.insert(name.clone(),value);}
  else if required.contains(name.as_str()){missing.push(name.clone());}
 }(json!(fields),missing)
}
/// Distinctive labels and original description lemmas are evidence from
/// the live catalog itself. The same calculation works on new providers;
/// there is no feature-specific vocabulary or selector table.
fn terms(text:&str,model:&control_language_structure::StructureModel)->BTreeSet<String>{
 let mut out=BTreeSet::new();
 for token in text.split(|c:char|!c.is_alphanumeric()).filter(|w|w.chars().count()>=3){let lower=token.to_lowercase();out.insert(lower.clone());
  if let Some(space)=&model.semantic{out.extend(space.lemmas(&lower).into_iter().filter(|s|s.chars().count()>=3));}}
 out
}
fn specificity(rows:&[Value],text:&str,model:&control_language_structure::StructureModel)->BTreeMap<String,Value>{
 let query=terms(text,model);let mut vocab=vec![];let mut frequency=BTreeMap::<String,usize>::new();
 for row in rows{let title=terms(row["title"].as_str().unwrap_or(""),model);let mut all=title.clone();all.extend(terms(row["description"].as_str().unwrap_or(""),model));for term in &all{*frequency.entry(term.clone()).or_default()+=1;}
  vocab.push((row["id"].as_str().unwrap_or("").to_owned(),title,all));}
 let weight=|term:&String|frequency.get(term).map(|n|((rows.len()+1)as f64/(*n+1)as f64).ln()).unwrap_or(0.0);
 let total=query.iter().map(weight).sum::<f64>();let mut out=BTreeMap::new();
 for (id,title,all) in vocab{let matching=query.intersection(&all).filter(|term|weight(term)>0.).cloned().collect::<Vec<_>>();let numerator=matching.iter().map(|term|weight(term)*if title.contains(term){1.5}else{1.0}).sum::<f64>();
  out.insert(id,json!({"score":if total>0.{numerator/(total*1.5)}else{0.0},"distinctOriginalCatalogTerms":matching}));}
 out
}
pub(crate) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let text=q["objective"].as_str().filter(|s|!s.trim().is_empty()).ok_or("E_TYPE: original integration objective")?;
 let c=&q["catalog"];let eligible=catalog(c)?.iter().filter(|r|r["ownerScopeReviewRequired"]!=true).cloned().collect::<Vec<_>>();let rows=eligible.as_slice();
 let descriptors=rows.iter().map(|r|json!({"id":r["id"],"title":r["title"],"description":r["description"],"sourceKind":"live-integration","inputFields":["objective"],"argumentContracts":[{"name":"objective","role":"original-user-objective"}],"pure":false,"publicationAuthorized":false})).collect::<Vec<_>>();
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20);
 let model=control_language_structure::embedded::model(memory)?;
 let language=integration_multilingual::language(text,q["language"].as_str(),memory)?;
 let(evidence,distinctive)=if language=="en"{let semantic=control_language_structure::embedded_semantic::model(model,memory)?;let boundary=control_language_structure::embedded_boundary::model(memory)?;let evidence=control_language_structure::objective::formulate_document(model,Some(semantic),Some(boundary),text,&descriptors,memory,cancel)?;(evidence,specificity(rows,text,model))}
 else{integration_multilingual::align(text,&language,rows,model,memory,q["grant"]["work"].as_u64().unwrap_or(4096),cancel)?};
 let mut options=vec![];
 for hypothesis in evidence["hypotheses"].as_array().into_iter().flatten(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: integration intent".into());}
  if hypothesis["primaryClauseCoverage"].as_u64().unwrap_or(0)==0||hypothesis["score"].as_f64().unwrap_or(0.)<=0.{continue;}
  let Some(row)=rows.iter().find(|r|r["id"]==hypothesis["capability"])else{continue;};
  let (mut inputs,mut missing)=bind(row,text);
  let mut typed_proposal=Value::Null;
  if row["typedContract"].is_object(){
   let explicit=inputs.get("payload").filter(|p|p.is_object());
   let proposed=super::partner_tool_intelligence::prepare_payload(q,row,text,explicit,cancel)?;
   let b=&proposed["body"];
   inputs=json!({"payload":b["payload"]});
   missing=b["missingArguments"].as_array().into_iter().flatten().map(|m|m["inputPath"].as_str().or_else(||m["reason"].as_str()).unwrap_or("typed payload").to_owned()).collect();
   if b["exactPayloadReadyForOwnerReview"]!=true&&missing.is_empty(){missing.push("exact reviewed typed payload".into());}
   typed_proposal=proposed;
  }
  let distinct=distinctive.get(row["id"].as_str().unwrap_or("")).cloned().unwrap_or(Value::Null);
  let relevance=hypothesis["score"].as_f64().unwrap_or(0.)+2.0*distinct["score"].as_f64().unwrap_or(0.);
  // A single-source capture cannot silently discard other explicit URLs,
  // and a multi-source research request cannot invent URLs.
  options.push(json!({"capability":row["id"],"provider":row["provider"],"partner":row["partner"],"action":row["action"],"authorityRevision":row["authorityRevision"],"title":row["title"],"revision":row["revision"],
   "access":row["access"],"score":relevance,"semanticScore":hypothesis["score"],"catalogSpecificity":distinct,"evidence":hypothesis["clauseEvidence"],"inputs":inputs,"missingInputs":missing,"readyForOwnerReview":missing.is_empty(),
   "typedPayloadProposal":typed_proposal,"typedContractDigest":row["typedContractDigest"],
   "authorityRequired":"existing-host-authorization","externalEffectsAuthorized":false}));
 }
 options.sort_by(|a,b|b["readyForOwnerReview"].as_bool().cmp(&a["readyForOwnerReview"].as_bool()).then_with(||b["score"].as_f64().unwrap_or(0.).total_cmp(&a["score"].as_f64().unwrap_or(0.))));
 let state=if options.is_empty(){"unresolved"}else{"hypotheses"};
 Ok(json!({"schema":"asterion.control.integration-intent/1","state":state,"originalObjective":text,"originalObjectiveSha256":asterion_store::persistence::hash(text.as_bytes()),"catalogRevision":c["catalogRevision"],"actualOriginalRequestLanguage":language,
    "options":options,"sourceObligationContract":evidence["sourceObligationContract"],"sourceWorkflowHypothesis":evidence["workflowHypothesis"],"unresolvedOriginalObjectivePreserved":true,"externalEffectsAuthorized":false,"executionObserved":false,"confirmationOrVerifiedIntentRequired":true}))
}

/// Materialize exact tool receipts as bounded, source-attributed observations
/// in the same native working knowledge used by conversation and Work.
/// A field is evidence that a provider returned a value, never a claim
/// that a crawled page is true or that a described operation is authorized.
pub(crate) fn observe(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 use super::semantic::{Atom,Epistemic,Fact,Interval,ReasonState};
 let receipt=&q["receipt"];let plan=&q["plan"];
 let source=q["sourceRoot"].as_str().filter(|v|!v.is_empty()).ok_or("E_SCOPE: original retained tool observation source")?;
 let raw=receipt["payloadJson"].as_str().ok_or("E_EVIDENCE: exact worker payload bytes")?;
 if receipt["schema"]!="asterion.control.integration-observation/1"||receipt["observedOnly"]!=true||receipt["externalEffectsAuthorized"]!=false||
 receipt["requestId"]!=plan["request_id"]||receipt["capability"]!=plan["capability"]||receipt["revision"]!=plan["revision"]||receipt["access"]!=plan["access"]||
 receipt["payloadSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){return Err("E_EVIDENCE: original tool receipt does not match confirmed plan".into());}
 let payload:Value=serde_json::from_str(raw).map_err(|e|e.to_string())?;
 let mut knowledge:ReasonState=serde_json::from_value(q["knowledge"].clone()).map_err(|e|format!("E_TYPE: original shared cognition context: {e}"))?;
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let need=crate::cognition::engineering::resident_bytes(&q["knowledge"])?.saturating_mul(2).saturating_add((raw.len()as u64).saturating_mul(12));
 if need>memory{return Ok(json!({"state":"suspended","minimumMemoryBytes":need,"externalEffectsAuthorized":false}));}
 let id=receipt["requestId"].as_str().unwrap_or("");
 let mut facts=vec![];let mut pending=vec![(String::new(),&payload)];
 while let Some((path,value))=pending.pop(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native receipt observation".into());}
  match value{
   Value::Object(m)=>for (k,v) in m{pending.push((format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),v));},
   Value::Array(a)=>{let atom=Atom{predicate:"tool_observed_collection_count".into(),arguments:vec![json!(id),json!(path),json!(a.len())],negative:false};
    facts.push(atom);for(i,v)in a.iter().enumerate(){pending.push((format!("{path}/{i}"),v));}},
   _=>facts.push(Atom{predicate:"tool_observed_field".into(),arguments:vec![json!(id),json!(path),value.clone()],negative:false})
  }
 }
 facts.push(Atom{predicate:"tool_observed_capability".into(),arguments:vec![json!(id),receipt["capability"].clone()],negative:false});
 let mut additions=vec![];
 for atom in facts{let fact_id=asterion_store::operative::digest("control.integration.observed-field",&json!({"source":source,"atom":atom})).map_err(|e|e.to_string())?;
  if !knowledge.bases.iter().any(|f|f.id==fact_id){additions.push(Fact{id:fact_id,atom,epistemic:Epistemic::Observed,sources:vec![source.into()],valid:Interval::default()});}}
 let count=additions.len();
 knowledge.revise(&BTreeSet::new(),&BTreeSet::new(),additions,vec![])?;
 Ok(json!({"schema":"asterion.control.native-integration-observation/1","state":"observed","sourceRoot":source,"requestId":id,"capability":receipt["capability"],"payloadSha256":receipt["payloadSha256"],
 "addedSourceAttributedFacts":count,"knowledge":knowledge,"actualReceiptObserved":true,"worldTruthEstablished":false,"externalEffectsAuthorized":false}))
}

/// Infer a typed scalar output port from actual admitted worker receipts.
/// The identity is a *path in a prior step's output*, not its sample value.
/// An objective referring to a particular collected item must identify its
/// position; ambiguous candidate paths must remain independent inputs.
fn observed_result_port(q:&Value,rows:&[Value],prior:&[String],field:&str,schema:&Value,role:&str,objective:&str)->Option<(Value,Value)>{
 let lower=objective.to_lowercase();let tokens=lower.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).collect::<BTreeSet<_>>();
 // Require evidence of a dependent objective rather than guessing that
 // identical types imply a dependency. Selection of the first item is an
 // explicit ordinal; other ambiguous collections remain unresolved.
 if !["then","from","using","after"].iter().any(|v|tokens.contains(v))||!["first","result","returned","discovered","previous","output"].iter().any(|v|tokens.contains(v)){return None;}
 let first=tokens.contains("first");let field_tokens=field.split('_').collect::<Vec<_>>();let terminal=field_tokens.last()?;
 let mut candidates=BTreeMap::<(usize,String),(Value,Value)>::new();let ty=schema["type"].as_str()?;
 for (position,id) in prior.iter().enumerate(){
  let descriptor=rows.iter().find(|r|r["id"]==id.as_str())?;
  for item in q["observations"].as_array().into_iter().flatten().take(64){let receipt=item.get("observation").unwrap_or(item);
   if receipt["schema"]!="asterion.control.integration-observation/1"||receipt["capability"]!=id.as_str()||receipt["revision"]!=descriptor["revision"]||receipt["observedOnly"]!=true||receipt["externalEffectsAuthorized"]!=false{continue;}
   let Some(raw)=receipt["payloadJson"].as_str().filter(|v|v.len()<=180000)else{continue;};if receipt["payloadSha256"]!=asterion_store::persistence::hash(raw.as_bytes()){continue;}
   let Ok(payload)=serde_json::from_str::<Value>(raw)else{continue;};let mut stack=vec![(String::new(),&payload,false)];
   while let Some((path,node,indexed))=stack.pop(){
    match node{
     Value::Object(m)=>for (k,v) in m{stack.push((format!("{path}/{}",k.replace('~',"~0").replace('/',"~1")),v,indexed));},
     Value::Array(a) if first=>if let Some(v)=a.first(){stack.push((format!("{path}/0"),v,true));},
     Value::Array(_)=>{},
     _=>{
      if indexed!=first{continue;}
      let name=path.rsplit('/').next().unwrap_or("");let same=name==field;
      let qualified_suffix=name==*terminal&&field_tokens.len()>1&&role.split('-').any(|part|field_tokens[..field_tokens.len()-1].contains(&part))&&field_tokens[..field_tokens.len()-1].iter().any(|part|descriptor["category"].as_str().is_some_and(|c|c==*part||c.strip_suffix('s')==Some(*part)));
      if !same&&!qualified_suffix{continue;}
      let compatible=match ty{"string"=>node.is_string(),"integer"=>node.as_i64().is_some()||node.as_u64().is_some(),"number"=>node.is_number(),"boolean"=>node.is_boolean(),_=>false};if !compatible{continue;}
      let binding=json!({"result":{"step":format!("step{}",position+1),"path":format!("/payload{path}")}});
      let witness=json!({"capability":id,"revision":receipt["revision"],"sourceRequest":receipt["requestId"],"payloadSha256":receipt["payloadSha256"],"observedPath":path,"targetArgument":field,"targetRole":role,"sourceType":ty,"selection":if indexed{"explicit-first-item"}else{"unique-scalar"},"sampleValueNotCopied":true});
      candidates.insert((position,path),(binding,witness));
     }
    }
   }
  }
 }
 if candidates.len()==1{candidates.into_values().next()}else{None}
}

/// Construct a genuine portable skill program from live service contracts.
/// Every accepted input is typed; known repeated roles share one parameter,
/// opaque or conflicting roles remain separate. The worker's exact version
/// and approval registry, not the native proposal, controls execution.
pub(crate) fn create_skill(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let original=q["objective"].as_str().filter(|v|!v.trim().is_empty()).ok_or("E_TYPE: original reusable skill objective")?;
 let c=&q["catalog"];let rows=catalog(c)?;
 let selected=if let Some(values)=q["selectedCapabilities"].as_array(){
  values.iter().map(|v|v.as_str().map(str::to_owned).ok_or("E_TYPE: selected source capability".to_owned())).collect::<Result<Vec<_>,_>>()?
 }else{
  let plan=execute(q,cancel)?;let mut options=plan["options"].as_array().cloned().unwrap_or_default();
  // Missing runtime arguments are precisely the new reusable skill's input
  // ports, rather than a reason to redirect to an unrelated ready service.
  options.sort_by(|a,b|b["score"].as_f64().unwrap_or(0.).total_cmp(&a["score"].as_f64().unwrap_or(0.)));
  let Some(best)=options.first()else{return Ok(json!({"state":"skill-objective-unresolved","externalEffectsAuthorized":false}));};
  let model=control_language_structure::embedded::model(q["grant"]["memoryBytes"].as_u64().unwrap_or(256<<20))?;
  // Preserve explicit sequencing boundaries from the original objective.
  // Distinct live service labels, not a per-skill implementation list,
  // establish which reusable operations are relevant to each clause.
  let segments=original.split(" then ").flat_map(|s|s.split(';')).map(str::trim).filter(|v|!v.is_empty()).collect::<Vec<_>>();
  if segments.len()>1{
   let mut chosen=vec![];
   for segment in segments{
    let scores=specificity(rows,segment,model);let mut ranked=rows.iter().filter(|v|v["ownerScopeReviewRequired"]!=true&&matches!(v["access"].as_str(),Some("local-read"|"public-source-read"))).map(|v|{
     let mut score=scores.get(v["id"].as_str().unwrap_or("")).and_then(|s|s["score"].as_f64()).unwrap_or(0.);
     // A clause's own declared language and a real prior output that can
     // satisfy a required parameter jointly support composition. A global
     // retrieval shortlist must not omit a later dependent operation.
     if score>0.&&v["inputSchema"]["required"].as_array().into_iter().flatten().filter_map(Value::as_str).any(|field|observed_result_port(q,rows,&chosen,field,&v["inputSchema"]["properties"][field],v["argumentRoles"][field].as_str().unwrap_or(""),original).is_some()){score+=0.35;}
     (v,score)
    }).collect::<Vec<_>>();
    ranked.sort_by(|a,b|b.1.total_cmp(&a.1));
    let Some((candidate,score))=ranked.first()else{return Ok(json!({"state":"skill-capability-selection-required","sourceHypotheses":plan,"externalEffectsAuthorized":false}));};
    if *score<=0.||ranked.get(1).is_some_and(|(_,r)|(r-score).abs()<0.04){return Ok(json!({"state":"skill-capability-selection-required","sourceHypotheses":plan,"unresolvedOriginalClause":segment,"externalEffectsAuthorized":false}));}
    let id=candidate["id"].as_str().unwrap_or("").to_owned();chosen.push(id);
   }chosen
  }else{
   let score=best["catalogSpecificity"]["score"].as_f64().unwrap_or(0.);
   if score<=0.||options.get(1).is_some_and(|r|(r["score"].as_f64().unwrap_or(0.)-best["score"].as_f64().unwrap_or(0.)).abs()<0.1){
    return Ok(json!({"state":"skill-capability-selection-required","sourceHypotheses":plan,"externalEffectsAuthorized":false}));
   }
   vec![best["capability"].as_str().unwrap_or("").into()]
  }
 };
 if selected.is_empty(){return Ok(json!({"state":"skill-objective-unresolved","externalEffectsAuthorized":false}));}
 let mut props=BTreeMap::<String,Value>::new();let mut parameter_roles=BTreeMap::<String,String>::new();let mut required=BTreeSet::<String>::new();let mut steps=vec![];let mut result_witnesses=vec![];
 for (i,id) in selected.iter().enumerate(){
  if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native skill creation".into());}
  let source=rows.iter().find(|row|row["id"]==id.as_str()).ok_or("E_SCOPE: selected skill service absent")?;
  if source["ownerScopeReviewRequired"]==true||!matches!(source["access"].as_str(),Some("local-read"|"public-source-read")){return Err("E_SCOPE: reviewed action requires its separate authority, not a read workflow".into());}
  let mut bindings=BTreeMap::<String,Value>::new();
  let field_schema=source["inputSchema"]["properties"].as_object().ok_or("E_TYPE: actual service parameter contract")?;
  let required_fields=source["inputSchema"]["required"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();
  for (field,schema) in field_schema{
   let role=source["argumentRoles"][field].as_str().unwrap_or("").to_owned();
   if let Some((binding,witness))=observed_result_port(q,rows,&selected[..i],field,schema,&role,original){bindings.insert(field.clone(),binding);result_witnesses.push(witness);continue;}
   let compatible=props.get(field).is_none_or(|old|old==schema&&parameter_roles.get(field)==Some(&role));
   let key=if compatible{field.clone()}else{format!("step{}_{}",i+1,field)};
   props.insert(key.clone(),schema.clone());parameter_roles.insert(key.clone(),role);
   if required_fields.contains(field.as_str()){required.insert(key.clone());}
   bindings.insert(field.clone(),json!({"input":key}));
  }
  steps.push(json!({"id":format!("step{}",i+1),"capability":id,"revision":source["revision"],"bindings":bindings}));
 }
 let workflow=json!({"schema":"asterion.control.integration-skill/1","originalObjective":original,"catalogRevision":c["catalogRevision"],
 "inputSchema":{"type":"object","properties":props,"required":required,"additionalProperties":false},"parameterRoles":parameter_roles,"steps":steps,"observedResultBindingWitnesses":result_witnesses,
 "externalEffectsAuthorized":false,"approvalRequiredForExecution":true});
 Ok(json!({"schema":"asterion.control.native-skill-creator/1","state":"typed-workflow-source-proposed","workflow":workflow,"workflowDigest":hash(&workflow)?,
 "selectedSourceCapabilities":selected,"ownerProvidedCapabilitySelection":q["selectedCapabilities"].is_array(),"originalObjectivePreserved":true,"executableDefinitionGenerated":true,"ownerApprovalRequired":true,
 "actualExecutionEstablished":false,"externalEffectsAuthorized":false}))
}
