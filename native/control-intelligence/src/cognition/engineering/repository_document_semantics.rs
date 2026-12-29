//! Bind original objective and repository documentation to resolved original
//! source callables using the shared native typed requirement parser. Each
//! requirement has an exact source span, a uniquely supported role, and
//! explicit conditions. The repair search never reads source assertions
//! reserved for independent post-freeze qualification.
use super::*;
use super::super::{repository_probe_objective as meaning,repository_autodiscovery};
#[path="repository_original_documentation.rs"]mod original_documentation;
struct RequirementSet{by_port:BTreeMap<String,Vec<Value>>,receipt:Value,explicit_objective_rules:usize}

pub(in super::super) fn eligible(q:&Value)->bool{q.get("checkpoint").is_none()&&q.get("entries").is_none()&&q["diagnoseOnly"]!=true&&q["repairFromOriginalAuthoredEvidence"]!=true&&original_documentation::may_have_original_prose(&q["snapshot"])&&q["snapshot"]["files"].as_array().is_some_and(|a|a.iter().any(|v|v["path"].as_str().is_some_and(|p|[".rs",".java",".kt",".kts",".py",".ts",".tsx",".go",".c",".h",".cc",".cpp",".hpp"].iter().any(|ext|p.ends_with(*ext)))))}
pub(in super::super) fn original_prose_inventory(q:&Value,c:&AtomicBool)->Result<Value,String>{let docs=original_documentation::inventory(&q["snapshot"],q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20)/4,c)?;Ok(json!({"actualOriginalRepositoryDocumentationFragments":docs.iter().map(|d|original_documentation::exact_witness(d,0,d.body.len()as u64)).collect::<Vec<_>>(),"actualSourceDocumentationNotOwnerExecutionAuthority":true,"completeOriginalRepositoryRequirementsEstablished":false}))}
// Parser-attested owning declaration, not a basename/suffix heuristic. A
// plain function symbol is exact only where it has no separate declaring
// type. Qualified symbols and declared type+symbol use the same path grammar.
fn exact_document_owner(owner:&str,path:&str,entry:&Value)->bool{
 if entry["path"].as_str()!=Some(path){return false;}
 let Some(symbol)=entry["symbol"].as_str()else{return false;};
 let canonical=|x:&str|x.replace("::",".");
 let actual=if let Some(ty)=entry["type"].as_str().filter(|v|!v.is_empty()){
  if symbol.contains('.')||symbol.contains("::"){canonical(symbol)}else{format!("{}.{}",canonical(ty),symbol)}
 }else{canonical(symbol)};
 canonical(owner)==actual
}
fn original_callable_catalog(ports:&BTreeMap<String,Port>)->Vec<Value>{
 ports.iter().map(|(name,p)|{
  let projection=&p.signature["inputProjection"];let declared_fields=projection["shape"]["fields"].as_object();
  let order=[&p.binding["parameters"],&p.declaration.indexed["declaredValueSignature"]["parameters"]].into_iter().filter_map(|rows|{
   let names=rows.as_array()?.iter().map(|v|v["name"].as_str().or_else(||v.as_str()).map(str::to_owned)).collect::<Option<Vec<_>>>()?;
   let fields=declared_fields?;let unique=names.iter().collect::<BTreeSet<_>>();
   (names.len()==fields.len()&&unique.len()==names.len()&&names.iter().all(|n|fields.contains_key(n))).then_some(names)
  }).next();
  json!({"portIdentity":name,"entry":p.entry,"inputProjection":projection,"returnProjection":p.signature["returnProjection"],"parameterOrder":order})
 }).collect()
}
fn source_requirements(objective:&str,source_docs:&[original_documentation::Document<'_>],ports:&BTreeMap<String,(Value,Value)>,callable_catalog:&[Value],c:&AtomicBool,b:&mut Budget)->Result<RequirementSet,String>{
 let mut sources=vec![original_documentation::Document{path:"original-owner-objective",body:objective,offset:0,full_sha:asterion_store::persistence::hash(objective.as_bytes()),origin:"original-owner-natural-language-objective",owner:None}];sources.extend_from_slice(source_docs);let mut by_port=BTreeMap::<String,Vec<Value>>::new();let mut mapped=vec![];let mut ambiguous=vec![];let mut unresolved=vec![];let mut explicit_objective_rules=0;
 for doc in sources{let path=doc.path;let body=doc.body;let mut grouped=BTreeMap::<(u64,u64),BTreeMap<String,Vec<Value>>>::new();
  let owned=doc.owner.as_deref().map(|owner|ports.iter().filter(|(_,p)|exact_document_owner(owner,path,&p.0)).map(|(n,_)|n.clone()).collect::<Vec<_>>());
  if owned.as_ref().is_some_and(|v|v.len()!=1){unresolved.push(json!({"actualOriginalRequirementWitness":original_documentation::exact_witness(&doc,0,body.len()as u64),"reason":"parser-attested documentation owner does not resolve uniquely to an executable original callable","candidatePublicRoles":owned}));continue;}
  for(n,p)in ports{if owned.as_ref().is_some_and(|v|v.first()!=Some(n)){continue;}if c.load(Ordering::Acquire){return Err("E_CANCELLED: native repository requirement interpretation".into());}b.spend(1,body.len()as u64)?;let mut entry=p.0.clone();entry["originalReturnShape"]=p.1["returnProjection"]["shape"].clone();if p.0["language"].as_str().or_else(||p.1["inputProjection"]["sourceLanguage"].as_str())==Some("python"){entry["diagnosticExceptionalContracts"]=json!(true);}entry["originalCallableCatalog"]=json!(callable_catalog.iter().filter(|row|row["portIdentity"].as_str()!=Some(n.as_str())).collect::<Vec<_>>());if owned.is_some(){entry["originalDocumentationOwnerBound"]=json!(true);}let mut role=repository_autodiscovery::words(n);role.extend(repository_autodiscovery::words(p.0["path"].as_str().unwrap_or("")));entry["discoveredSourceRoleTokens"]=json!(role);
   for rule in meaning::derive(body,&entry,&p.1["inputProjection"])?{if !meaning::expected_matches_shape(&rule,&p.1["returnProjection"]["shape"])||rule["contract"].get("expectedReferenceObservation").is_some(){continue;}let span=&rule["contract"]["sourceSpan"];let Some((a,z))=span[0].as_u64().zip(span[1].as_u64())else{continue;};grouped.entry((a,z)).or_default().entry(n.clone()).or_default().push(rule);}
  }
  let mut resolved=BTreeSet::new();for ((a,z),mut candidates)in grouped{let top=candidates.values().filter_map(|v|v.first()).map(|r|meaning::role_score(&r["contract"]["inferredSourceRole"])).max();let winners=candidates.iter().filter(|(_,r)|r.first().is_some_and(|r|Some(meaning::role_score(&r["contract"]["inferredSourceRole"]))==top)).map(|(n,_)|n.clone()).collect::<Vec<_>>();
   let identity=original_documentation::exact_witness(&doc,a,z);
   if winners.len()!=1{ambiguous.push(json!({"source":identity,"candidatePublicRoles":winners,"reason":"no unique original callable role"}));continue;}
   let n=&winners[0];let rules=candidates.remove(n).unwrap();if path=="original-owner-objective"{explicit_objective_rules+=rules.len();}
   for rule in &rules{mapped.push(json!({"source":identity,"publicPort":n,"rule":rule,"roleBindingHypothesis":rule["contract"].get("inferredSourceRole").is_some()}));}
   resolved.insert((a,z));by_port.entry(n.clone()).or_default().extend(rules);
  }
  for(a,z)in meaning::clause_spans(body){let phrase=body[a..z].trim();if phrase.is_empty(){continue;}let normative=phrase.split(|ch:char|!ch.is_alphabetic()).any(|w|matches!(w.to_ascii_lowercase().as_str(),"must"|"should"|"shall"|"required"|"never"|"always"));
   if (path=="original-owner-objective"||normative)&&!resolved.iter().any(|(x,y)|*x>=a as u64&&*y<=z as u64){unresolved.push(json!({"actualOriginalRequirementWitness":original_documentation::exact_witness(&doc,a as u64,z as u64),"originalText":phrase,"reason":"no unambiguous supported typed behavioral requirement established"}));}}
 }
 Ok(RequirementSet{by_port,receipt:json!({"derivedRequirements":mapped,"ambiguousOriginalRequirementRoles":ambiguous,"unresolvedOriginalIntent":unresolved,"originalTextRewritten":false,"roleBindingIsSemanticHypothesis":true,"independentUnderstandingOfAllOriginalIntentEstablished":false}),explicit_objective_rules})
}
fn at_path<'a>(x:&'a Value,path:&Value)->Option<&'a Value>{let mut a=x;for key in path.as_array()?{a=a.get(key.as_str()?)?;}Some(a)}
fn assign_path(x:&mut Value,path:&Value,value:Option<Value>)->Option<()>{let (last,parents)=path.as_array()?.split_last()?;let mut a=x;for key in parents{a=a.get_mut(key.as_str()?)?;}let key=last.as_str()?;let fields=a.as_object_mut()?;if let Some(v)=value{fields.insert(key.into(),v);}else{fields.remove(key);}Some(())}
fn witness_projection(projection:&Value,rule:&Value,seed:usize)->Option<Value>{let shape=&projection["shape"];let mut x=generated(shape,seed,0)?;let conditions=rule["contract"]["conditions"].as_array()?;
 // Exact typed relations are solved by assigning boundary-adjacent values
 // to the original input paths; recheck every relation after assignment.
 for _ in 0..conditions.len().max(1){for row in conditions{if meaning::condition_covers(row,&x){continue;}let path=&row["path"];let op=row["operator"].as_str()?;if op=="absent"{assign_path(&mut x,path,None)?;continue;}
  let wanted=if let Some(expr)=row.get("valueExpression"){at_path(&x,&expr["path"])?.clone()}else{row.get("value").cloned().unwrap_or(Value::Null)};
  let next=match op{"eq"=>wanted,"ne"=>match wanted{Value::Bool(v)=>json!(!v),Value::String(v)=>json!(format!("{v}{seed}")),Value::Number(v)=>json!(v.as_i64()?.checked_add(1)?),_=>return None},"gt"=>json!(wanted.as_i64()?.checked_add(1)?),"lt"=>json!(wanted.as_i64()?.checked_sub(1)?),"le"|"ge"=>wanted,_=>return None};assign_path(&mut x,path,Some(next))?;}}
 if meaning::covers(rule,&x)&&source_projection::matches(projection,&x).ok()?{Some(x)}else{None}
}
fn witness(p:&Port,rule:&Value,seed:usize)->Option<Value>{witness_projection(&p.signature["inputProjection"],rule,seed)}
// A documentary equation can depend on another original source-owned
// callable. Resolve by the exact linked identity, not merely its spelling.
// If independent original documentation defines that helper's result, use
// that requirement rather than propagating its possibly defective behavior.
fn expectation(rules:&[Value],input:&Value,ports:&BTreeMap<String,Port>,known:&BTreeMap<String,(Value,Value)>,all_rules:&BTreeMap<String,Vec<Value>>,active:&mut BTreeSet<String>,evidence:&mut Vec<Value>,b:&mut Budget,c:&AtomicBool)->Result<Option<(Value,Vec<Value>)>,String>{
 let mut found:Option<Value>=None;let mut ids=vec![];
 for rule in rules{
  if !meaning::covers(rule,input)||rule["contract"].get("expectedSourceException").is_some(){continue;}
  let expected=meaning::expected_for_input_contextual(rule,input,|target,args|{
   let Some(name)=target["portIdentity"].as_str()else{return Ok(None);};
   let Some((entry,signature))=known.get(name)else{return Ok(None);};
   if target["entry"]!=*entry||target["inputProjection"]!=signature["inputProjection"]||target["returnProjection"]!=signature["returnProjection"]||!source_projection::matches(&signature["inputProjection"],args)?{return Ok(None);}
   if !active.insert(name.to_owned()){return Ok(None);}
   let result=(||->Result<Option<Value>,String>{
    let documented=all_rules.get(name).map(Vec::as_slice).unwrap_or(&[]);
    let applicable=documented.iter().any(|r|meaning::covers(r,args));
    if let Some((value,ids))=expectation(documented,args,ports,known,all_rules,active,evidence,b,c)?{
     if !source_projection::matches_value_shape(&signature["returnProjection"]["shape"],&value)?{return Ok(None);}
     evidence.push(json!({"actualOriginalHelperIdentity":name,"actualOriginalHelperEntry":entry,"input":args,"actualOriginalHelperDocumentaryContractIds":ids,"output":value,"actualHelperOutputDerivedFromOriginalRequirement":true}));
     return Ok(Some(value));
    }
    // A documented but unresolved operand is not an independent oracle.
    if applicable{return Ok(None);}
    let Some(helper)=ports.get(name)else{return Ok(None);};
    let Some(actual)=observed_execution(helper,args,b,c)?else{return Ok(None);};
    evidence.push(json!({"actualOriginalHelperIdentity":name,"actualOriginalHelperEntry":helper.entry,"input":args,"output":actual["output"],"actualOriginalHelperNativeReceipt":actual["receipt"],"actualHelperOutputObservedNotIndependentlyQualified":true}));
    Ok(Some(actual["output"].clone()))
   })();
   active.remove(name);result
  })?;
  let Some(value)=expected else{continue;};
  if found.as_ref().is_some_and(|old|old!=&value){return Err("E_EVIDENCE: original documented expectations conflict on the same typed invocation".into());}
  found=Some(value);ids.push(rule["id"].clone());
 }
 Ok(found.map(|v|(v,ids)))
}

fn samples(p:&Port,rules:&[Value],seed:usize,max:usize)->Vec<Value>{let shape=&p.signature["inputProjection"]["shape"];let mut seen=BTreeSet::new();let mut out=vec![];let mut add=|x:Value|{if out.len()<max&&seen.insert(x.to_string()){out.push(x);}};
 if let Some(domain)=finite_domain(shape,32){for x in domain{add(x);}}
 for i in seed..seed+32{for rule in rules{
  if let Some(x)=witness(p,rule,i){add(x.clone());for shaped in meaning::structured_witnesses(rule,&x){if source_projection::matches(&p.signature["inputProjection"],&shaped).ok()==Some(true)&&meaning::covers(rule,&shaped){add(shaped);}}}
 }if let Some(x)=generated(shape,i,0){for rule in rules{for shaped in meaning::structured_witnesses(rule,&x){if source_projection::matches(&p.signature["inputProjection"],&shaped).ok()==Some(true)&&meaning::covers(rule,&shaped){add(shaped);}}}add(x);}}out}
/// Source-only original semantic requirement mapping, independent of all
/// executable import/VM support. The exact source declaration catalogue
/// represents typed hypotheses, never observed behavior.
/// Evaluate only original documentary equations when constructing expected
/// development cases. Never read a generated body or invoke an original
/// helper to manufacture an expected answer. A missing helper definition or
/// contradictory clause remains unresolved.
fn static_contract_expectation(name:&str,input:&Value,catalog:&BTreeMap<String,(&source_port_inventory::Declaration,&Value,&Vec<Value>)>,active:&mut BTreeSet<String>,witnesses:&mut Vec<Value>,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: static original contract evaluation plan".into());}b.spend(1,1)?;
 if !active.insert(name.to_owned()){return Ok(None);}
 let result=(||->Result<Option<Value>,String>{
  let Some((declaration,signature,rules))=catalog.get(name)else{return Ok(None);};
  if !source_projection::matches(&signature["inputProjection"],input)?{return Ok(None);}
  let mut expected=None;let mut evidence=Vec::new();
  for rule in *rules{
   if !meaning::covers(rule,input){continue;}
   if rule["contract"].get("expectedSourceException").is_some()||rule["contract"].get("expectedReferenceObservation").is_some(){return Ok(None);}
   let value=meaning::expected_for_input_contextual(rule,input,|target,args|{
    let Some(helper)=target["portIdentity"].as_str()else{return Ok(None);};
    let Some((owned,typed,_))=catalog.get(helper)else{return Ok(None);};
    if target["entry"]!=owned.entry||target["inputProjection"]!=typed["inputProjection"]||target["returnProjection"]!=typed["returnProjection"]{return Ok(None);}
    static_contract_expectation(helper,args,catalog,active,witnesses,b,c)
   })?;
   let Some(value)=value else{return Ok(None);};
   if !source_projection::matches_value_shape(&signature["returnProjection"]["shape"],&value)?{return Ok(None);}
   if expected.as_ref().is_some_and(|old|old!=&value){return Err("E_EVIDENCE: contradictory original typed documentary outcome".into());}
   expected=Some(value);evidence.push(rule["id"].clone());
  }
  if let Some(value)=expected.as_ref(){witnesses.push(json!({"actualOriginalSourceDeclarationIdentity":name,"actualOriginalSourceEntry":declaration.entry,"actualOriginalInput":input,"actualOriginalContractRuleIds":evidence,"actualOriginalDerivedExpectedReturn":value,"actualCandidateSourceRead":false}));}
  Ok(expected)
 })();active.remove(name);result
}

/// Construct a reproducible source-contract-derived development assessment
/// plan before any candidate source is created. This is not a held independent
/// qualification plan: the same original requirements inform implementation
/// and expected results, and the original interpretation remains reviewable.
fn static_original_case_plan(targets:&[(source_port_inventory::Declaration,Value,Vec<Value>)],b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let catalog=targets.iter().map(|(d,s,r)|(d.name.clone(),(d,s,r))).collect::<BTreeMap<_,_>>();
 let mut declarations=Vec::new();
 for (d,signature,rules) in targets{
  let projection=&signature["inputProjection"];let shape=&projection["shape"];
  let mut cases=Vec::new();let mut seen=BTreeSet::new();let mut unresolved=BTreeSet::new();
  for (i,rule) in rules.iter().enumerate(){
   if c.load(Ordering::Acquire){return Err("E_CANCELLED: static original assessment case planning".into());}
   let mut generated_inputs=Vec::new();
   // Multiple boundary assignments and structured contrastive witnesses are
   // derived from the exact declared shape, not application family examples.
   for seed in [i,i.saturating_add(1),i.saturating_add(7),i.saturating_add(15)]{
    b.spend(1,1)?;
    if let Some(x)=witness_projection(projection,rule,seed){generated_inputs.push(x.clone());generated_inputs.extend(meaning::structured_witnesses(rule,&x));}
    if let Some(x)=generated(shape,seed,0){generated_inputs.push(x);}
   }
   let mut resolved=false;
   for input in generated_inputs{
    b.spend(1,1)?;
    if !source_projection::matches(projection,&input)?||!meaning::covers(rule,&input){continue;}
    let mut evidence=Vec::new();let Some(expected)=static_contract_expectation(&d.name,&input,&catalog,&mut BTreeSet::new(),&mut evidence,b,c)?else{continue;};
    resolved=true;
    if seen.insert(input.to_string()){
     let body=json!({"originalEntry":d.entry,"originalInput":input,"originalExpectedReturn":expected,"actualOriginalDocumentaryComputationWitnesses":evidence});
     let identity=digest("control.original-static-documentary-development-case",&body)?;
     cases.push(json!({"id":identity,"body":body,"actualCandidateGeneratedLabelsUsed":false,"actualIndependentHeldQualificationCase":false,"actualExecutionEstablished":false}));
    }
   }
   if !resolved{unresolved.insert(rule["id"].to_string());}
  }
  declarations.push(json!({"actualOriginalTypedDeclaration":d.entry,"actualOriginalDeclaredInputProjection":projection,"actualOriginalDeclaredReturnProjection":signature["returnProjection"],"actualOriginalDerivedDevelopmentCases":cases,"actualOriginalUnresolvedContractRuleIds":unresolved}));
 }
 let result=json!({"schema":"asterion.control.original-static-documentary-development-plan/1","actualOriginalTypedDevelopmentAssessmentPlans":declarations,"actualExpectedValuesDerivedFromOriginalContractNotCandidate":true,"actualIndependentlyAuthoredUnfamiliarQualificationStillRequired":true,"actualCompilerOrRuntimeExecuted":false,"externalEffectsAuthorized":false});
 b.memory(&result)?;Ok(result)
}

pub(in super::super) fn static_requirements(snapshot:&Value,objective:&str,declared:&[(source_port_inventory::Declaration,Value)],memory:u64,b:&mut Budget,c:&AtomicBool)->Result<(Vec<(source_port_inventory::Declaration,Value,Vec<Value>)>,Value),String>{
 let docs=original_documentation::inventory(snapshot,memory/4,c)?;
 let mut ports=BTreeMap::new();let mut catalog=vec![];
 for(d,signature)in declared{if ports.insert(d.name.clone(),(d.entry.clone(),signature.clone())).is_some(){return Err("E_INTEGRITY: duplicate static original declaration identity".into());}
 let projection=&signature["inputProjection"];let order=d.indexed["declaredValueSignature"]["parameters"].as_array().and_then(|rows|{let names=rows.iter().map(|r|r["name"].as_str().or_else(||r.as_str()).map(str::to_owned)).collect::<Option<Vec<_>>>()?;let fields=projection["shape"]["fields"].as_object()?;let unique=names.iter().collect::<BTreeSet<_>>();(names.len()==fields.len()&&unique.len()==names.len()&&names.iter().all(|n|fields.contains_key(n))).then_some(names)});
 catalog.push(json!({"portIdentity":d.name,"entry":d.entry,"inputProjection":projection,"returnProjection":signature["returnProjection"],"parameterOrder":order,"originalExecutableBodyEstablished":false}));}
 let req=source_requirements(objective,&docs,&ports,&catalog,c,b)?;
 let targets=declared.iter().filter_map(|(d,s)|Some((d.clone(),s.clone(),req.by_port.get(&d.name)?.clone()))).collect::<Vec<_>>();
 let mut receipt=req.receipt;
 receipt["actualOriginalStaticDevelopmentAssessmentPlan"]=match b.investigation_slice(4){Ok(mut child)=>{let plan=static_original_case_plan(&targets,&mut child,c);b.settle_investigation(&child)?;match plan{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"actualOriginalStaticAssessmentPlanUnresolved":e})}},Err(e)=>json!({"actualOriginalStaticAssessmentPlanUnresolved":e})};
 Ok((targets,receipt))
}
pub(in super::super) fn try_run(q:&Value,c:&AtomicBool)->Result<Option<Value>,String>{if !eligible(q){return Ok(None);}
 let objective=nonempty(q,"probeObjective")?;let mut b=Budget::new(q)?;b.memory(q)?;let m=q["grant"]["memoryBytes"].as_u64().unwrap_or(128<<20);let s=&q["snapshot"];let hashes=source_hashes(s)?;
 let (ports,unlinked)=match documentary_inventory(s,m,c,&mut b){Ok(inventory)=>inventory,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>return Ok(None)};
 let docs=original_documentation::inventory(s,m/4,c)?;
 let mut requirement_ports=ports.iter().map(|(name,p)|(name.clone(),(p.entry.clone(),p.signature.clone()))).collect::<BTreeMap<_,_>>();
 for (d,_) in &unlinked{if let Some(signature)=source_port_inventory::declared_from_source(s,d,&q["grant"],&mut b,c)?{requirement_ports.insert(d.name.clone(),(d.entry.clone(),signature));}}
 let mut callable_catalog=original_callable_catalog(&ports);
 // Typed original missing declarations are valid names and signatures for
 // documentary computation composition, not observed executable helpers.
 for(d,_)in &unlinked{let Some((entry,signature))=requirement_ports.get(&d.name)else{continue;};
  let projection=&signature["inputProjection"];let order=d.indexed["declaredValueSignature"]["parameters"].as_array().and_then(|rows|{
   let names=rows.iter().map(|v|v["name"].as_str().or_else(||v.as_str()).map(str::to_owned)).collect::<Option<Vec<_>>>()?;
   let fields=projection["shape"]["fields"].as_object()?;let unique=names.iter().collect::<BTreeSet<_>>();
   (names.len()==fields.len()&&unique.len()==names.len()&&names.iter().all(|n|fields.contains_key(n))).then_some(names)
  });
  callable_catalog.push(json!({"portIdentity":d.name,"entry":entry,"inputProjection":projection,"returnProjection":signature["returnProjection"],"parameterOrder":order,"originalExecutableBodyEstablished":false}));
 }
 let req=source_requirements(&objective,&docs,&requirement_ports,&callable_catalog,c,&mut b)?;
 let unlinked_receipts=unlinked.iter().map(|(d,error)|json!({"originalDeclaration":d.entry,"declarationIdentity":d.name,"actualOriginalLinkFailure":error,"executableSourceNotEstablished":true,"originalTypedDeclaration":requirement_ports.get(&d.name).map(|p|&p.1)})).collect::<Vec<_>>();
 // No supported requirement means preserve the ordinary repository discovery
 // path. Partial/ambiguous meanings of admitted requirements remain visible.
 if req.by_port.is_empty(){return Ok(None);}
 // Exact missing bodies can be synthesized jointly before any of the
 // mutually dependent original ports must link. The candidate is isolated;
 // source-derived observation alone does not establish independent owner
 // acceptance or authorize activating the repository.
 let targets=unlinked.iter().filter_map(|(declaration,_)|{
  let signature=requirement_ports.get(&declaration.name)?.1.clone();let rules=req.by_port.get(&declaration.name)?;
  Some((declaration.clone(),signature,rules.clone()))
 }).collect::<Vec<_>>();
 let mut cases=vec![];let mut used=BTreeSet::new();let mut coverage=BTreeSet::<String>::new();let mut unknown=vec![];let mut fitted=0;
 for(n,p)in &ports{let empty=vec![];let rules=req.by_port.get(n).unwrap_or(&empty);for input in samples(p,rules,0,48){
   if rules.iter().any(|r|r["contract"].get("expectedSourceException").is_some()&&meaning::covers(r,&input)){continue;}
   let mut helper_evidence=vec![];let mut active=BTreeSet::from([n.clone()]);if let Some((want,ids))=expectation(rules,&input,&ports,&requirement_ports,&req.by_port,&mut active,&mut helper_evidence,&mut b,c)?{for id in &ids{if let Some(s)=id.as_str(){coverage.insert(s.into());}}let reference=json!({"actualOriginalDocumentaryContractIds":ids,"actualOriginalDocumentarySourceRequirements":req.receipt["derivedRequirements"].as_array().into_iter().flatten().filter(|r|r["publicPort"].as_str()==Some(n.as_str())&&ids.iter().any(|id|id==&r["rule"]["id"])).collect::<Vec<_>>(),"actualOriginalExpectedContractValue":want,"actualOriginalHelperEvidence":helper_evidence,"actualIndependentReferenceExecutionEstablished":false,"actualOriginalDocumentationDerivedFitHypothesis":true});add_case(&mut cases,&mut used,n,&input,&want,"native-derived-original-objective-or-documentation-contract",&reference,p,&mut b,c)?;fitted+=1;}
   else if let Some(before)=observe(p,&input,&mut b,c)?{unknown.push((n.clone(),input,before));}
 }}
 let has_source_exceptions=req.by_port.values().flatten().any(|r|r["contract"].get("expectedSourceException").is_some());
 let(outcome_cases,outcome_evidence)=if has_source_exceptions{super::missing_contract::collect_source_outcome_cases(s,&ports,&req.by_port,0,m,&mut b,c)?}else{(vec![],Value::Null)};
 let source_exception_mismatch=outcome_evidence["actualOriginalSourceOutcomeObservations"].as_array().into_iter().flatten().any(|r|r["actualOriginalSourceExceptionMismatch"]==true);
 for row in outcome_evidence["actualOriginalSourceOutcomeObservations"].as_array().into_iter().flatten(){for rule in row["actualOriginalExpectedSourceExceptionRules"].as_array().into_iter().flatten(){if let Some(id)=rule["id"].as_str(){coverage.insert(id.to_owned());}}}
 // Unknown downstream behaviors are not presumed correct or wrong. They
 // are assessed after freeze independently from explicit contract fitting.
 let mut investigation=b.investigation_slice(2)?;
 let attempted=search(q,s,&hashes,&ports,&cases,&mut investigation,c);b.settle_investigation(&investigation)?;
 let (mut result,mut frozen)=match attempted{Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")=>(receipt_state("native-repository-repair-unresolved-under-declared-search",cases.iter().filter(|r|r.before.as_ref()!=Some(&r.expected)).count(),&ports,&cases,&b),None),Err(e)=>return Err(e)};
 if targets.is_empty()&&frozen.is_none()&&matches!(result["state"].as_str(),Some("native-repository-repair-unresolved-under-declared-search"|"native-repository-source-alternative-scope-exceeded")){
  if let Some((candidate,evidence))=super::missing_contract::propose_linked_joint(s,&ports,&req.by_port,&cases,&unknown,m,&mut b,c)?{
   result["actualPriorLocalCausalSourceSearchState"]=result["state"].clone();result["state"]=json!("native-complete-original-documentary-computation-candidate-frozen");result["actualNativeWholeComputationSourceReification"]=evidence;result["frozenSourceCandidateDigest"]=json!(candidate.pin);frozen=Some(candidate);
  }
 }
 let mut need_exception_draft=source_exception_mismatch;
 if source_exception_mismatch{
  match super::missing_contract::propose_exception_joint(s,&ports,&req.by_port,&cases,&unknown,&outcome_cases,frozen.as_ref(),m,&mut b,c)?{
   Some((candidate,evidence))=>{result["actualPriorOrdinarySourceSearchState"]=result["state"].clone();result["state"]=json!("native-original-declared-source-outcome-candidate-frozen");result["actualNativeDeclaredSourceOutcomeReification"]=evidence;result["frozenSourceCandidateDigest"]=json!(candidate.pin);frozen=Some(candidate);need_exception_draft=false;},
   None=>{result["actualPriorOrdinarySourceSearchState"]=result["state"].clone();result["state"]=json!("native-original-declared-source-outcome-repair-unresolved");result["actualWholeSourceCandidateNotEstablished"]=json!(true);if targets.is_empty(){frozen=None;}}
  }
 }
 result["actualOriginalTaggedSourceOutcomeInvestigation"]=outcome_evidence;
 if !targets.is_empty(){
  match super::missing_contract::propose_mixed_outcome_joint(s,&targets,&ports,&req.by_port,&cases,&unknown,&outcome_cases,need_exception_draft,frozen.as_ref(),m,&mut b,c)?{
   Some((candidate,evidence))=>{
    for row in evidence["actualReopenedMissingAndBlockedSourceObservations"].as_array().into_iter().flatten(){
     for rule in row["actualOriginalDocumentaryRules"].as_array().into_iter().flatten(){if let Some(id)=rule["id"].as_str(){coverage.insert(id.to_owned());}}
    }
    result["actualPriorLinkedSourceSearchState"]=result["state"].clone();result["state"]=json!("native-original-mixed-missing-and-linked-source-candidate-frozen");result["actualNativeMixedSourceTransactionEvidence"]=evidence;result["actualWholeSourceCandidateNotEstablished"]=json!(false);result["frozenSourceCandidateDigest"]=json!(candidate.pin);frozen=Some(candidate);
   },
   None=>{result["actualPriorLinkedSourceSearchState"]=result["state"].clone();result["state"]=json!("native-original-mixed-requirement-transaction-unresolved");result["actualWholeSourceCandidateNotEstablished"]=json!(true);frozen=None;}
  }
 }
 let unexercised=req.by_port.values().flatten().filter(|r|!coverage.contains(r["id"].as_str().unwrap_or(""))).map(|r|r["id"].clone()).collect::<Vec<_>>();
 result["schema"]=json!("asterion.control.documented-repository-objective-repair/1");result["nativeDocumentedCandidate"]=json!(true);result["originalObjective"]=json!(objective);result["originalObjectiveEvidence"]=req.receipt;result["actualUnlinkedOriginalDeclarations"]=json!(unlinked_receipts);result["allOriginalDeclaredCallableImplementationsLinked"]=json!(unlinked.is_empty());result["explicitOwnerObjectiveRules"]=json!(req.explicit_objective_rules);result["actualContractFittingInvocations"]=json!(fitted);result["unexercisedOriginalContractIds"]=json!(unexercised);result["objectiveNaturalLanguageInterpretationProven"]=json!(false);result["independentReferenceSourceSupplied"]=json!(false);result["complete"]=json!(true);result["objectiveComplete"]=json!(false);result["originalSnapshotModified"]=json!(false);
 if fitted==0&&outcome_cases.is_empty()&&frozen.is_none(){result["state"]=json!("native-original-documentation-no-valid-typed-contract-witnesses");return Ok(Some(result));}
 let Some(frozen)=frozen else{return Ok(Some(result));};
 let mut documentary_replay=vec![];let mut authored_replay=vec![];let mut downstream_changes=vec![];let mut all=unexercised.is_empty();let mut disjoint_authored=0;
 for(n,p)in &ports{let updated=&frozen.next[n];let empty=vec![];let rules=req.by_port.get(n).unwrap_or(&empty);
  for input in samples(p,rules,101,48){if rules.iter().any(|r|r["contract"].get("expectedSourceException").is_some()&&meaning::covers(r,&input)){continue;}if used.contains(&(n.clone(),input.to_string())){continue;}let mut helper_evidence=vec![];let mut active=BTreeSet::from([n.clone()]);if let Some((want,ids))=expectation(rules,&input,&ports,&requirement_ports,&req.by_port,&mut active,&mut helper_evidence,&mut b,c)?{let actual=observe(updated,&input,&mut b,c)?;let matched=actual.as_ref()==Some(&want);all&=matched;documentary_replay.push(json!({"port":n,"input":input,"expected":want,"candidate":actual,"matched":matched,"contractIds":ids,"actualOriginalHelperEvidence":helper_evidence,"independentlyAuthoredEvaluation":false}));}}
  // Only here, after the source candidate digest is frozen, extract actual
  // separately authored original assertion expectations.
  for row in authored::discover(s,&p.entry,&p.binding,m/4,c)?.0{let ev=&row["evidence"];let input=&ev["input"];let want=&ev["expected"]["value"];let actual=observe(updated,input,&mut b,c)?;let matched=actual.as_ref()==Some(want);all&=matched;let disjoint=!used.contains(&(n.clone(),input.to_string()));if disjoint{disjoint_authored+=1;}
   authored_replay.push(json!({"port":n,"originalSourceEvidence":ev,"input":input,"expected":want,"candidate":actual,"matched":matched,"inputNotUsedForSemanticFitting":disjoint}));}
 }
 // The original authored evidence partition is opened only after the
 // mixed candidate is frozen, also for formerly unlinked declarations.
 if result["actualNativeMixedSourceTransactionEvidence"].is_object(){
  for(d,_,_)in &targets{
   let updated=match link(&frozen.revised,d,m,c,&mut b){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>return Err(e),_=>{all=false;continue;}};
   for row in authored::discover(s,&updated.entry,&updated.binding,m/4,c)?.0{
    let ev=&row["evidence"];let input=&ev["input"];let want=&ev["expected"]["value"];let actual=observe(&updated,input,&mut b,c)?;let matched=actual.as_ref()==Some(want);all&=matched;
    // Development sample membership for newly reopened ports is retained
    // by their mixed candidate receipts rather than the old linked ledger.
    let used_for_missing=result["actualNativeMixedSourceTransactionEvidence"]["actualReopenedMissingAndBlockedSourceObservations"].as_array().into_iter().flatten().filter(|v|v["originalDeclaration"]==d.entry).any(|v|v["actualSourceDerivedBehaviorObservations"].as_array().into_iter().flatten().any(|r|r["partition"]=="source-derived-development"&&r["input"]==*input));
    if !used_for_missing{disjoint_authored+=1;}
    authored_replay.push(json!({"port":d.name,"actualOriginalPreviouslyUnlinkedDeclaration":true,"originalSourceEvidence":ev,"input":input,"expected":want,"candidate":actual,"matched":matched,"inputNotUsedForSemanticFitting":!used_for_missing}));
   }
  }
 }
 for(n,input,before)in unknown{let actual=observe(&frozen.next[&n],&input,&mut b,c)?;if actual.as_ref()!=Some(&before){downstream_changes.push(json!({"port":n,"input":input,"originalObservation":before,"candidateObservation":actual,"requirementMeaningUnresolved":true}));}}
 if has_source_exceptions{
  let original_tagged=super::missing_contract::qualify_source_outcome_cases(&frozen.next,&outcome_cases,&mut b,c)?;
  let (fresh_cases,fresh_original_evidence)=super::missing_contract::collect_source_outcome_cases(s,&ports,&req.by_port,101,m,&mut b,c)?;
  let fresh_tagged=super::missing_contract::qualify_source_outcome_cases(&frozen.next,&fresh_cases,&mut b,c)?;
  all&=original_tagged["allOriginalSourceOutcomeCasesMatched"]==true&&fresh_tagged["allOriginalSourceOutcomeCasesMatched"]==true;
  // A contradictory or unresolved source-declared requirement never
  // borrows a successful ordinary return or unrelated runtime failure.
  let unresolved=result["actualOriginalTaggedSourceOutcomeInvestigation"]["actualUnresolvedSourceOutcomeRequirements"].as_array().is_some_and(|v|!v.is_empty())||fresh_original_evidence["actualUnresolvedSourceOutcomeRequirements"].as_array().is_some_and(|v|!v.is_empty());
  all&=!unresolved;result["actualOriginalTaggedSourceOutcomeQualification"]=original_tagged;result["actualFreshOriginalSourceOutcomeEvidence"]=fresh_original_evidence;result["actualFreshTaggedSourceOutcomeQualification"]=fresh_tagged;
 }
 result["freshDocumentDerivedObservationsAfterFreeze"]=json!(documentary_replay);result["independentlyAuthoredOriginalAssertionsAfterFreeze"]=json!(authored_replay);result["independentDisjointAuthoredInputs"]=json!(disjoint_authored);result["unresolvedDownstreamBehaviorChanges"]=json!(downstream_changes);result["allExplicitContractAndAuthoredChecksMatched"]=json!(all);result["receipt"]=b.receipt();
 if !all {result["state"]=json!("native-frozen-documentary-repair-failed-original-evidence");return Ok(Some(result));}
 let fully_interpreted=result["originalObjectiveEvidence"]["unresolvedOriginalIntent"].as_array().is_some_and(Vec::is_empty)&&result["originalObjectiveEvidence"]["ambiguousOriginalRequirementRoles"].as_array().is_some_and(Vec::is_empty)&&req.explicit_objective_rules>0&&(unlinked.is_empty()||result["actualNativeMixedSourceTransactionEvidence"]["actualOriginalMissingBodiesReified"].as_u64().unwrap_or(0)+result["actualNativeMixedSourceTransactionEvidence"]["actualOriginalBlockedPeersReopenedWithoutChangingBodies"].as_u64().unwrap_or(0)==unlinked.len()as u64);
 let independent=disjoint_authored>0;result["independentOriginalAuthoredQualificationEstablished"]=json!(independent);result["completeOriginalIntentMapped"]=json!(fully_interpreted);
 result["state"]=json!(if independent&&fully_interpreted&&downstream_changes.is_empty(){"native-documentary-repository-source-repair-proposed"}else{"native-documentary-repository-source-candidate-needs-independent-objective-evidence"});artifact(&mut result,s,&hashes,&frozen)?;
 let source_edits=result["actualSourceTransaction"]["sourceEdits"].as_array().unwrap().iter().map(|x|json!({"path":x["path"],"beforeSha256":x["beforeSha256"],"afterSha256":x["afterSha256"],"replacementSource":x["afterSource"]})).collect::<Vec<_>>();
 result["editableCandidateArtifact"]=json!({"schema":"asterion.control.editable-repository-source-candidate/1","originalObjective":result["originalObjective"],"candidateDigest":frozen.pin,"sourceEdits":source_edits,"originalSourceManifest":hashes,"independentOriginalAuthoredQualificationEstablished":independent,"objectiveMeaningUnresolved":!fully_interpreted,"externalHostExecutionAuthorized":false,"publicationAuthorized":false,"originalSnapshotModified":false});Ok(Some(result))
}
