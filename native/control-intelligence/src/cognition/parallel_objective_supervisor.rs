//! Objective-level multi-lane native planning over real registered pure
//! reviewed-source capabilities and exact owner-selected source snapshots.
//! No executor, model duplication, new authority, source publication or
//! unsupported dependency guesses. Host materializes this reviewed bundle in
//! the existing encrypted scheduler with its actual resource locks.
use serde_json::{json,Value};use std::collections::BTreeMap;use std::sync::atomic::{AtomicBool,Ordering};
fn required<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.trim().is_empty()).ok_or_else(||format!("E_TYPE: exact supervisor {k}"))}
fn pin(domain:&str,v:&Value)->Result<String,String>{asterion_store::operative::digest(domain,v).map_err(|e|e.to_string())}
fn hex(s:&str)->bool{s.len()==64&&s.bytes().all(|b|b.is_ascii_digit()||(b'a'..=b'f').contains(&b))}
fn kind(s:&Value)->&str{s["sourceKind"].as_str().unwrap_or("exact-reviewed-repository")}
fn digest(s:&Value)->Option<&str>{s["snapshotDigest"].as_str().or_else(||s["scopeDigest"].as_str())}
fn supported(k:&str)->bool{matches!(k,"exact-reviewed-repository"|"exact-reviewed-public-research-origin"|"exact-reviewed-document"|"exact-reviewed-native-skill")}
fn name_match(scope:&Value,objective:&str)->bool{["name","alias","shortAlias"].into_iter().any(|k|scope[k].as_str().is_some_and(|alias|contains(objective,alias)))}
fn words(s:&str)->Vec<String>{s.split(|c:char|!c.is_alphanumeric()).filter(|v|!v.is_empty()).map(str::to_lowercase).collect()}
fn contains(hay:&str,needle:&str)->bool{let hay=words(hay);let needle=words(needle);!needle.is_empty()&&hay.windows(needle.len()).any(|w|w==needle)}
fn exact_span(text:&str,spans:&Value)->Result<(usize,usize,String),String>{
 let mut start=usize::MAX;let mut end=0;
 for v in spans.as_array().ok_or("E_EVIDENCE: original clause source spans")?{let a=v[0].as_u64().ok_or("E_TYPE: source span start")? as usize;let b=v[1].as_u64().ok_or("E_TYPE: source span end")?as usize;if a>=b||!text.is_char_boundary(a)||!text.is_char_boundary(b)||b>text.len(){return Err("E_EVIDENCE: source span outside original objective".into());}start=start.min(a);end=end.max(b);}
 if start>=end{return Err("E_EVIDENCE: no exact clause source span".into());}Ok((start,end,text[start..end].trim().into()))
}
pub(crate) fn from_analysis(objective:&str,root:&str,analysis:&Value,descriptors:&[Value],sources:&[Value])->Result<Value,String>{
 let mut indexes=BTreeMap::<String,&Value>::new();for d in descriptors{let id=required(d,"id")?;if d["pure"]!=true||d["publicationAuthorized"]!=false||!supported(kind(d))||d["inputFields"]!=json!(["objective"]){continue;}if indexes.insert(id.into(),d).is_some(){return Err("E_INTEGRITY: duplicate registered capability".into());}}
 let mut reviewed=BTreeMap::<String,&Value>::new();for s in sources{let identity=digest(s).ok_or("E_SCOPE: exact source identity")?;required(s,"name")?;required(s,"project")?;let k=kind(s);if !supported(k)||!hex(identity)||reviewed.insert(identity.into(),s).is_some(){return Err("E_INTEGRITY: exact owner reviewed source scope".into());}
  if k=="exact-reviewed-repository"{required(s,"taskId")?;}else if k=="exact-reviewed-public-research-origin"{let resource=required(s,"resourceScope")?;if s["seed"].as_str().is_none()||s["origin"].as_str().is_none()||s["descriptorRevision"].as_str().is_none_or(|v|!hex(v))||resource.strip_prefix("control:scoped-public-research:").is_none_or(|v|!hex(v)){return Err("E_EVIDENCE: exact owner reviewed public source scope".into());}}else if k=="exact-reviewed-document"{required(s,"sourceRoot")?;required(s,"sourceRevision")?;let sha=required(s,"sourceSha256")?;if !hex(sha)||required(s,"resourceScope")?.strip_prefix("control:reviewed-document:").is_none_or(|v|!hex(v)){return Err("E_EVIDENCE: exact owner reviewed document scope".into());}}else if k=="exact-reviewed-native-skill"{let capsule=required(s,"capsuleDigest")?;let id=required(s,"capabilityId")?;let registry=required(s,"skillId")?;if !hex(capsule)||!registry.starts_with("native:")||id!=format!("skill.compute_{capsule}")||required(s,"resourceScope")?!=format!("control:approved-native-skill:{capsule}")||!hex(required(s,"pairingScope")?)||!hex(required(s,"revision")?)||!hex(required(s,"artifactSha256")?)||!hex(required(s,"reviewedInputsSha256")?)||s["version"].as_u64().unwrap_or(0)==0||s["approvalMs"].as_u64().unwrap_or(0)==0||!s["reviewedInputs"].is_object(){return Err("E_EVIDENCE: exact approved pure skill and reviewed input scope".into());}}
 }
 if reviewed.is_empty(){return Err("E_SCOPE: original owner-reviewed source snapshots required".into());}
 let primary=analysis["primaryClauses"].as_array().ok_or("E_EVIDENCE: original primary objective clauses")?;let mut lanes=Vec::<Value>::new();let mut unresolved=vec![];
 if primary.len()<2||primary.len()>16{return Ok(json!({"state":"unresolved","reason":"At least two independent original objective clauses required.","externalEffectsAuthorized":false}));}
 // Preserve all original constraints. An unsupported ordering/condition is
 // a reason to require clarification, never to claim parallel independence.
 if !analysis["constraintClauses"].as_array().is_some_and(Vec::is_empty){return Ok(json!({"state":"unresolved","reason":"Original constraint clauses require explicit dependency interpretation.","actualConstraints":analysis["constraintClauses"],"externalEffectsAuthorized":false}));}
 let hypotheses=analysis["hypotheses"].as_array().ok_or("E_EVIDENCE: actual registered capability retrieval")?;
 for clause in primary{let mut ranked=Vec::<(f64,&Value,&Value)>::new();
  for h in hypotheses{if h["readyForReview"]!=true||h["executionAuthorized"]!=false||h["publicationAuthorized"]!=false{continue;}let Some(id)=h["capability"].as_str().filter(|id|indexes.contains_key(*id))else{continue;};let Some(w)=h["clauseEvidence"].as_array().into_iter().flatten().find(|r|r["clause"]==*clause&&r["primary"]==true)else{continue;};
  let score=w["matchScore"].as_f64().unwrap_or(0.);if score>0.0&&score.is_finite(){let _=id;ranked.push((score,h,w));}}
  ranked.sort_by(|a,b|b.0.total_cmp(&a.0));let Some((score,h,w))=ranked.first().copied()else{unresolved.push(json!({"clause":clause,"reason":"No actual registered pure reviewed source capability."}));continue;};
  if ranked.get(1).is_some_and(|r|(score-r.0).abs()<0.02){
   let(start,end,_)=exact_span(objective,&w["sourceSpans"])?;
   // A parser may expose a non-root member already contained in the exact
   // original span of a reviewed directive. Preserve its words and meaning
   // inside that lane instead of inventing a second unrelated operation.
   // A distinct root or directive-bearing member never receives this treatment.
   let inside=lanes.iter_mut().find(|lane|w["relation"]!="root"&&w["directiveMorphology"]==false&&lane["semanticSelection"]["sentence"]==w["sentence"]&&lane["boundingOriginalByteSpan"][0].as_u64().unwrap()<=start as u64&&lane["boundingOriginalByteSpan"][1].as_u64().unwrap()>=end as u64);
   if let Some(lane)=inside{if lane["retainedContainedClauseEvidence"].is_null(){lane["retainedContainedClauseEvidence"]=json!([]);}lane["retainedContainedClauseEvidence"].as_array_mut().unwrap().push(w.clone());continue;}
   unresolved.push(json!({"clause":clause,"reason":"Capability selection not unique.","actualClauseEvidence":w,"actualCandidateCapabilities":ranked.iter().take(3).map(|p|json!({"capability":p.1["capability"],"score":p.0})).collect::<Vec<_>>()}));continue;
  }
  let id=required(h,"capability")?;let mut spans=w["sourceSpans"].as_array().cloned().ok_or("E_EVIDENCE: original primary clause spans")?;
  let links=h["clauseEvidence"].as_array().ok_or("E_EVIDENCE: original clause scope evidence")?;
  for row in links{if row["clause"]==*clause||primary.contains(&row["clause"]){continue;}let mut at=row["parent"].as_u64().unwrap_or(0);let mut seen=std::collections::BTreeSet::new();while at>0&&seen.insert(at){if json!(at)==*clause{spans.extend(row["sourceSpans"].as_array().into_iter().flatten().cloned());break;}if primary.contains(&json!(at)){break;}at=links.iter().find(|r|r["clause"]==at).and_then(|r|r["parent"].as_u64()).unwrap_or(0);}}
  spans.sort_by_key(|r|(r[0].as_u64(),r[1].as_u64()));spans.dedup();let span_value=json!(spans);let(start,end,subgoal)=exact_span(objective,&span_value)?;
  let capability_kind=kind(indexes[id]);let compatible=reviewed.values().filter(|s|kind(s)==capability_kind&&(capability_kind!="exact-reviewed-native-skill"||s["capabilityId"]==id)).copied().collect::<Vec<_>>();let candidates=compatible.iter().filter(|s|name_match(s,&subgoal)).copied().collect::<Vec<_>>();let names_other=reviewed.values().any(|s|(kind(s)!=capability_kind||(capability_kind=="exact-reviewed-native-skill"&&s["capabilityId"]!=id))&&name_match(s,&subgoal));
  let source=if candidates.len()==1&&!names_other{candidates[0]}else if candidates.is_empty()&&compatible.len()==1&&!names_other{compatible[0]}else{unresolved.push(json!({"clause":clause,"originalSubobjective":subgoal,"requiredSourceKind":capability_kind,"reason":"Unique compatible reviewed source scope not established from objective clause."}));continue;};
  let (plan_kind,resource)=match capability_kind{"exact-reviewed-repository"=>("local-work",format!("reviewed-repository:{}",digest(source).unwrap())),"exact-reviewed-public-research-origin"=>("public-discovery-work",required(source,"resourceScope")?.to_owned()),"exact-reviewed-document"=>("document-objective-work",required(source,"resourceScope")?.to_owned()),"exact-reviewed-native-skill"=>("approved-skill-work",required(source,"resourceScope")?.to_owned()),_=>return Err("E_SCOPE: unsupported reviewed source capability".into())};
  let lane=json!({"id":format!("lane{}",lanes.len()+1),"capability":id,"sourceKind":capability_kind,"sourceScopeDigest":digest(source),"originalSubobjective":subgoal,"originalSourceSpans":span_value,"boundingOriginalByteSpan":[start,end],"plan":{"kind":plan_kind,"capability":id,"inputs":{"objective":subgoal}},"sourceScope":source,"semanticSelection":w,"sourceCapabilityTitle":indexes[id]["title"],"actualHostResourceScope":resource,"publicationAuthorized":false,"externalEffectsAuthorized":false});
  if lanes.iter().any(|old|old["plan"]==lane["plan"]&&old["sourceScope"]==lane["sourceScope"]){continue;}lanes.push(lane);
 }
 if lanes.len()<2||!unresolved.is_empty(){return Ok(json!({"state":"unresolved","originalObjective":objective,"candidateLanes":lanes,"unresolvedClauses":unresolved,"externalEffectsAuthorized":false}));}
 // Source-span overlap is a real unresolved concurrency dependency. Same
 // reviewed source scope conservatively serializes; distinct scopes are
 // independent for these registered isolated/read-only operations.
 for i in 0..lanes.len(){for j in i+1..lanes.len(){let a=&lanes[i]["boundingOriginalByteSpan"];let b=&lanes[j]["boundingOriginalByteSpan"];if a[0].as_u64().unwrap()<b[1].as_u64().unwrap()&&b[0].as_u64().unwrap()<a[1].as_u64().unwrap(){return Ok(json!({"state":"unresolved","reason":"Overlapping original clause scope; independent ordering not established.","candidateLanes":lanes,"externalEffectsAuthorized":false}));}}}
 // Explicit temporal/conditional words remain unresolved, irrespective of
 // parser's uncertain attachment; this is constraint preservation.
 let ordered=lanes.iter().map(|lane|(lane["boundingOriginalByteSpan"][0].as_u64().unwrap()as usize,lane["boundingOriginalByteSpan"][1].as_u64().unwrap()as usize)).collect::<Vec<_>>();let temporal=|s:&str|words(s).iter().any(|w|matches!(w.as_str(),"then"|"after"|"before"|"unless"|"if"|"until"|"once"));
 if ordered.windows(2).any(|p|p[0].1<=p[1].0&&temporal(&objective[p[0].1..p[1].0]))||ordered.iter().any(|(start,end)|words(&objective[*start..*end]).first().is_some_and(|w|matches!(w.as_str(),"then"|"after"|"before"|"unless"|"if"|"until"|"once"))){return Ok(json!({"state":"unresolved","reason":"Original inter-lane temporal/conditional scope needs explicit verified dependency planning.","candidateLanes":lanes,"externalEffectsAuthorized":false}));}
 let mut previous=BTreeMap::<String,String>::new();let mut frontiers:Vec<Vec<Value>>=Vec::new();let mut levels=BTreeMap::<String,usize>::new();for lane in &mut lanes{
  let id=required(lane,"id")?.to_owned();let resource=required(lane,"actualHostResourceScope")?.to_owned();let prior=previous.insert(resource,id.clone());let level=prior.as_ref().and_then(|p|levels.get(p)).map(|l|l+1).unwrap_or(0);while frontiers.len()<=level{frontiers.push(vec![]);}frontiers[level].push(json!(id));levels.insert(id,level);lane["resourcePredecessors"]=json!(prior.into_iter().collect::<Vec<_>>());lane["dependencies"]=json!([]);
 }
 let body=json!({"schema":"asterion.control.reviewed-parallel-objective-bundle/1","originalObjective":objective,"originalSource":root,"originalObjectiveSha256":asterion_store::persistence::hash(objective.as_bytes()),"lanes":lanes,"candidateFrontiers":frontiers,"analysisSourceRevision":analysis["modelRevision"],"resourceIndependenceBasis":"distinct exact owner-reviewed source capabilities/resources; same resource lock serializes but independent failed lane does not block another; live scheduler and original source authority still required","actualConcurrentExecution":false,"ownerReviewRequired":true,"sourcePublicationAuthorized":false,"externalEffectsAuthorized":false});
 Ok(json!({"schema":"asterion.control.native-parallel-objective-plan/1","state":"review-required","body":body,"digest":pin("control.reviewed-parallel-objective-bundle",&body)?,"externalEffectsAuthorized":false}))
}
pub(crate) fn execute(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let original=required(q,"objective")?;let root=required(q,"sourceRoot")?;let descriptors=q["descriptors"].as_array().ok_or("E_TYPE: actual registered capabilities")?;let sources=q["sources"].as_array().ok_or("E_SCOPE: owner-reviewed source scopes")?;
 if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native autonomous work supervisor".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);let model=control_language_structure::embedded::model(memory)?;let semantic=control_language_structure::embedded_semantic::model(model,memory)?;let boundary=control_language_structure::embedded_boundary::model(memory)?;
 let analysis=control_language_structure::objective::formulate_document(model,Some(semantic),Some(boundary),original,descriptors,memory,cancel)?;
 from_analysis(original,root,&analysis,descriptors,sources)
}
