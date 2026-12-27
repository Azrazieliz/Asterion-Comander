//! Ground original requirement role hypotheses in actual source declarations,
//! attached documentation, acquired lexical sense records and separately
//! executed original source behavior. A renamed or unfamiliar callable may
//! compete without a literal predicate-name match; a lexical relation alone
//! never establishes requested behavior or external action authority.
use super::*;
use super::super::super::{repository_authored_evidence as authored,repository_probe_objective as contract};
type R<T>=Result<T,String>;
pub(super) type Alignment=BTreeMap<(u64,String,String),Value>;
fn source_snapshots<'a>(q:&'a Value,root:&str)->BTreeMap<String,&'a Value>{let mut out=BTreeMap::new();for row in q["reviewedSourceRepositories"].as_array().into_iter().flatten(){if let Some(r)=row["sourceRoot"].as_str(){out.insert(r.into(),&row["snapshot"]);}}if q["snapshot"]["files"].as_array().is_some_and(|x|!x.is_empty()){out.insert(root.into(),&q["snapshot"]);}out}
fn source_row<'a>(snapshot:&'a Value,path:&str)->Option<&'a Value>{snapshot["files"].as_array()?.iter().find(|f|f["path"]==path)}
fn doc_row(path:&str,source:&str,a:usize,z:usize,kind:&str)->Option<Value>{let text=source.get(a..z)?;if text.trim().is_empty(){return None;}Some(json!({"actualSourcePath":path,"actualSourceSha256":hash(source),"actualSourceSpan":[a,z],"actualDocumentationText":text,"actualAttachedSourceEvidenceKind":kind,"actualSourceCommentMeaningEstablished":false}))}
fn docs(owned:&Owned,snapshot:&Value,memory:u64)->Vec<Value>{
 let p=&owned.port;
 let Some(path)=p.declaration.entry["path"].as_str()else{return vec![];};
 let Some(symbol)=p.declaration.entry["symbol"].as_str()else{return vec![];};
 let Some(row)=source_row(snapshot,path)else{return vec![];};
 let Some(source)=row["source"].as_str()else{return vec![];};
 if row.get("sha256").is_some_and(|pin|pin!=&json!(hash(source))){return vec![];}
 let mut out=vec![];
 if p.declaration.language=="rust"{
  if(source.len()as u64).saturating_mul(64)<=memory{
   if let Ok(ast)=syn::parse_file(source){
    use syn::spanned::Spanned;
    let matches=ast.items.iter().filter_map(|i|if let syn::Item::Fn(f)=i{(f.sig.ident==symbol).then_some(f)}else{None}).collect::<Vec<_>>();
    if let [f]=matches.as_slice(){for a in &f.attrs{if !a.path().is_ident("doc"){continue;}let range=a.span().byte_range();if let Some(row)=doc_row(path,source,range.start,range.end,"exact-rust-function-doc-attribute"){out.push(row);}}}
   }
  }
 }else if p.declaration.language=="python"{
  if let Ok(ast)=super::super::super::python_syntax::module(source,memory){
   let functions=ast["body"].as_array().into_iter().flatten().filter(|n|n["_type"]=="FunctionDef"&&n["name"]==symbol).collect::<Vec<_>>();
   if let [f]=functions.as_slice(){
    if let Some(first)=f["body"].as_array().and_then(|v|v.first()).filter(|n|n["_type"]=="Expr"&&n["value"]["_type"]=="Constant"&&n["value"]["value"].is_string()){
     let lines=super::super::super::python_syntax::line_starts(source);
     let offset=|line:&Value,column:&Value|line.as_u64().and_then(|n|n.checked_sub(1)).and_then(|n|lines.get(n as usize)).and_then(|n|column.as_u64().and_then(|col|n.checked_add(col as usize)));
     if let Some((a,z))=offset(&first["lineno"],&first["col_offset"]).zip(offset(&first["end_lineno"],&first["end_col_offset"])){if let Some(row)=doc_row(path,source,a,z,"exact-python-function-leading-docstring"){out.push(row);}}
    }
   }
  }
 }
 // For other typed declarations, use only a directly attached original
 // comment, never unrelated repository prose or a fabricated description.
 if out.is_empty(){
  if let Some(a)=p.declaration.indexed["sourceSpan"][0].as_u64().map(|n|n as usize){
   if let Some(before)=source.get(..a){
    let trimmed=before.trim_end();let end=trimmed.len();
    if trimmed.ends_with("*/"){
     if let Some(start)=trimmed.rfind("/**"){if let Some(row)=doc_row(path,source,start,end,"contiguous-original-declaration-doc-comment"){out.push(row);}}
    }else{
     let mut start=end;for line in trimmed.split_inclusive('\n').collect::<Vec<_>>().into_iter().rev(){let t=line.trim();if t.starts_with("///")||t.starts_with("// ")||t.starts_with("# "){start=start.saturating_sub(line.len());}else{break;}}
     if start<end{if let Some(row)=doc_row(path,source,start,end,"contiguous-original-declaration-line-comment"){out.push(row);}}
    }
   }
  }
 }
 out
}
fn add_terms(text:&str,kind:&str,origin:&Value,out:&mut BTreeMap<String,Vec<Value>>){
 let mut pin=origin.clone();if let Some(fields)=pin.as_object_mut(){for k in ["actualDocumentationText","literalFixtureBindings","input","expected"]{fields.remove(k);}}
 for term in words(text){out.entry(term).or_default().push(json!({"actualRoleTermEvidenceKind":kind,"actualOriginalSourceEvidence":pin}));}
}
fn forms(word:&str,model:&control_language_structure::StructureModel)->BTreeSet<String>{let mut result=BTreeSet::from([word.to_owned()]);if let Some(semantic)=&model.semantic{result.extend(semantic.lemmas(word).into_iter().map(|s|s.to_lowercase()));}result.retain(|v|!v.is_empty());result}
fn entity_terms(req:&Value,body:&Value)->BTreeSet<String>{let ids=req["directEntityRoleCandidates"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();body["entityRoleHypotheses"].as_array().into_iter().flatten().filter(|r|r["roleId"].as_str().is_some_and(|id|ids.contains(id))).flat_map(|r|r["sourceHeadForms"].as_array().into_iter().flatten().chain(r["compoundSourceRole"].as_array().into_iter().flatten())).filter_map(Value::as_str).flat_map(words).collect()}
fn source_observe(owned:&Owned,input:&Value,b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{let p=&owned.port;if !source_projection::matches(&p.signature["inputProjection"],input)?{return Ok(None);}match b.run(&p.program,input,c){Ok(actual)if source_projection::matches_value_shape(&p.signature["returnProjection"]["shape"],&actual["output"])?=>Ok(Some(json!({"input":input,"state":"observed-completion","output":actual["output"],"actualNativeSourceReceipt":actual["receipt"]}))),Ok(_)=>Ok(None),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>Err(e),Err(_)=>Ok(None)}}
fn authored_behavior(owned:&Owned,snapshot:&Value,memory:u64,b:&mut Budget,c:&AtomicBool)->R<(Vec<Value>,Vec<Value>,Value)>{
 let p=&owned.port;let (rows,profile)=match authored::discover(snapshot,&p.declaration.entry,&p.actual_source_binding["originalEntryBinding"],memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>return Ok((vec![],vec![],json!({"actualOriginalAuthoredSourceBehaviorUnresolved":e})))};
 let mut results=vec![];let mut observations=vec![];let mut seen=BTreeMap::<String,Value>::new();for row in rows{b.spend(1,1)?;let e=&row["evidence"];let input=&e["input"];let actual=if let Some(x)=seen.get(&input.to_string()){x.clone()}else{let Some(actual)=source_observe(owned,input,b,c)?else{continue;};seen.insert(input.to_string(),actual.clone());observations.push(actual.clone());actual};
 let assessment=authored::assess(e,&actual);results.push(json!({"actualOriginalAuthoredAssertion":row,"actualOriginalSourceObservation":actual,"actualOriginalSourceAssertionAssessment":assessment}));}
 Ok((results,observations,profile))
}
fn assign(value:&mut Value,path:&Value,desired:Option<Value>)->Option<()>{let (last,parents)=path.as_array()?.split_last()?;let mut local=value;for p in parents{local=local.get_mut(p.as_str()?)?;}let key=last.as_str()?;let fields=local.as_object_mut()?;if let Some(x)=desired{fields.insert(key.into(),x);}else{fields.remove(key);}Some(())}
fn at<'a>(v:&'a Value,path:&Value)->Option<&'a Value>{let mut x=v;for p in path.as_array()?{x=x.get(p.as_str()?)?;}Some(x)}
fn witness(shape:&Value,rule:&Value,seed:usize)->Option<Value>{let mut x=boundary_value(shape,seed,0)?;let conditions=rule["contract"]["conditions"].as_array()?;
 for _ in 0..conditions.len().max(1){for r in conditions{if contract::condition_covers(r,&x){continue;}let op=r["operator"].as_str()?;let path=&r["path"];if op=="absent"{assign(&mut x,path,None)?;continue;}if op=="present"{return None;}
 let wanted=if let Some(expr)=r.get("valueExpression"){at(&x,&expr["path"])?.clone()}else{r.get("value")?.clone()};let new=match op{"eq"|"ge"|"le"=>wanted,"gt"=>json!(wanted.as_i64()?.checked_add(1)?),"lt"=>json!(wanted.as_i64()?.checked_sub(1)?),"ne"=>match wanted{Value::Bool(v)=>json!(!v),Value::Number(v)=>json!(v.as_i64()?.checked_add(1)?),Value::String(v)=>json!(format!("{v}{seed}")),_=>return None},_=>return None};assign(&mut x,path,Some(new))?;}}
 (contract::covers(rule,&x)&&source_projection::matches_value_shape(shape,&x).ok()?).then_some(x)}
fn objective_contracts(owned:&Owned,objective:&str,req:&Value,source_terms:&BTreeSet<String>,semantic_aliases:&BTreeSet<String>,observations:&[Value],b:&mut Budget,c:&AtomicBool)->R<Value>{
 let p=&owned.port;let mut entry=p.declaration.entry.clone();entry["discoveredSourceRoleTokens"]=json!(source_terms.union(semantic_aliases).cloned().collect::<BTreeSet<_>>());let shape=&p.signature["inputProjection"]["shape"];let output=&p.signature["returnProjection"]["shape"];let pred=req["predicateSpan"].as_array().and_then(|v|Some((v.first()?.as_u64()?,v.get(1)?.as_u64()?)));
 let rules=contract::derive(objective,&entry,&p.signature["inputProjection"])?.into_iter().filter(|r|{let a=r["contract"]["sourceSpan"][0].as_u64();let z=r["contract"]["sourceSpan"][1].as_u64();pred.is_some_and(|(x,y)|a.is_some_and(|a|a<=x)&&z.is_some_and(|z|z>=y))&&r["contract"].get("expectedReferenceObservation").is_none()&&r["contract"].get("expectedSourceException").is_none()&&contract::expected_matches_shape(r,output)}).collect::<Vec<_>>();
 let mut matches=vec![];let mut failed=vec![];let mut exercised=BTreeSet::new();for rule in &rules{let mut actuals=observations.iter().filter(|r|contract::covers(rule,&r["input"])).cloned().collect::<Vec<_>>();let mut seen=actuals.iter().map(|r|r["input"].to_string()).collect::<BTreeSet<_>>();for seed in 0..4{if let Some(input)=witness(shape,rule,seed){if seen.insert(input.to_string()){if let Some(row)=source_observe(owned,&input,b,c)?{actuals.push(row);}}}}for row in actuals{let Some(expected)=contract::expected_for_input(rule,&row["input"])else{continue;};let case=json!({"actualOriginalRequirementContract":rule,"actualIndependentlyDerivedOriginalExpectedValue":expected,"actualOriginalSourceObservation":row,"actualRequiredOutcomeMatched":expected==row["output"]});exercised.insert(rule["id"].to_string());if expected==row["output"]{matches.push(case);}else{failed.push(case);}}}
 Ok(json!({"actualOriginalRequirementRules":rules,"actualOriginalRequirementRulesExercised":exercised.len(),"actualOriginalRequirementSourceMatches":matches,"actualOriginalRequirementSourceContradictions":failed,"actualOriginalRequirementMeaningIndependentlyEstablished":false}))
}
fn intervention(owned:&Owned,entity:&BTreeSet<String>,observations:&[Value],b:&mut Budget,c:&AtomicBool)->R<Vec<Value>>{
 let shape=&owned.port.signature["inputProjection"]["shape"];let Some(fields)=shape["fields"].as_object()else{return Ok(vec![]);};let baseline=if let Some(row)=observations.first(){Some(row.clone())}else{let mut found=None;for seed in 0..4{if let Some(input)=boundary_value(shape,seed,0){if let Some(row)=source_observe(owned,&input,b,c)?{found=Some(row);break;}}}found};let Some(baseline)=baseline else{return Ok(vec![]);};let mut evidence=vec![];
 for(k,t)in fields{if entity.is_disjoint(&words(k)){continue;}for seed in 0..5{let Some(next)=boundary_value(t,seed,0)else{continue;};if baseline["input"].get(k)==Some(&next){continue;}let mut input=baseline["input"].clone();input[k]=next;let Some(changed)=source_observe(owned,&input,b,c)?else{continue;};if changed["output"]!=baseline["output"]{evidence.push(json!({"actualOriginalEntityInputRole":k,"actualUnchangedOtherOriginalInputFields":true,"actualOriginalBaselineSourceObservation":baseline,"actualSingleRoleChangedSourceObservation":changed,"actualOriginalSourceOutputInfluenced":true,"actualRequestedMeaningIndependentlyEstablished":false}));break;}}}Ok(evidence)
}
/// Targeted acquisition only, preserving exact source/lexical identities and
/// spending at most a fraction of the existing whole-project native grant.
pub(super) fn discover(q:&Value,objective:&str,root:&str,body:&Value,catalog:&[Owned],model:&control_language_structure::StructureModel,b:&mut Budget,c:&AtomicBool)->R<(Alignment,Value)>{
 let snapshots=source_snapshots(q,root);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let lexical_available=memory/4>=control_language_structure::lexical_knowledge::minimum_verification_memory().unwrap_or(u64::MAX);
 let mut child=match b.investigation_slice(8){Ok(v)=>v,Err(_)=>return Ok((Alignment::new(),json!({"actualSourceRoleAcquisitionResourcePending":true})))};
 let mut mapped=Alignment::new();let mut profiles=vec![];let mut lexical_cache=BTreeMap::<String,BTreeMap<String,usize>>::new();let mut concepts=BTreeMap::<String,Value>::new();let mut processed=0usize;
 let scan=(||->R<()>{for owned in catalog{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source semantic role acquisition".into());}child.spend(1,1)?;let p=&owned.port;let Some(snapshot)=snapshots.get(&owned.root).copied()else{continue;};let source_docs=docs(owned,snapshot,memory/4);let mut terms=BTreeMap::<String,Vec<Value>>::new();let origin=json!({"actualSourceEntry":p.declaration.entry,"actualOriginalSourceClosure":p.actual_source_binding["actualSourceClosure"],"actualNativeProgramDigest":p.program_digest});add_terms(p.declaration.entry["symbol"].as_str().unwrap_or(""),"original-callable-name",&origin,&mut terms);for doc in &source_docs{add_terms(doc["actualDocumentationText"].as_str().unwrap_or(""),"exact-attached-source-documentation",doc,&mut terms);}
 let (assertions,observations,extraction)=authored_behavior(owned,snapshot,memory/4,&mut child,c)?;for a in &assertions{if a["actualOriginalSourceAssertionAssessment"]["matched"]==true{let e=&a["actualOriginalAuthoredAssertion"]["evidence"];add_terms(e["testSymbol"].as_str().unwrap_or(""),"separately-executed-original-authored-assertion-role",e,&mut terms);}}
 let source_terms=terms.keys().cloned().collect::<BTreeSet<_>>();let fields=p.signature["inputProjection"]["shape"]["fields"].as_object().into_iter().flatten().chain(p.signature["returnProjection"]["shape"]["fields"].as_object().into_iter().flatten()).flat_map(|(k,_)|words(k)).collect::<BTreeSet<_>>();let mut source_senses=BTreeMap::<String,BTreeSet<String>>::new();
 if lexical_available{for term in &source_terms{for lemma in forms(term,model){if !lexical_cache.contains_key(&lemma){child.spend(1,1)?;let senses=match bank.original_candidates(&lemma,"v",c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>BTreeMap::new()};lexical_cache.insert(lemma.clone(),senses);}for sense in lexical_cache[&lemma].keys(){source_senses.entry(sense.clone()).or_default().insert(term.clone());}}}}
 let mut eligible=0usize;for req in body["originalRequirementNodes"].as_array().into_iter().flatten(){if req["negativeDirectiveSignal"]==true{continue;}let Some(id)=req["sourceClauseId"].as_u64()else{continue;};let predicates=req["candidatePredicateForms"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(words).collect::<BTreeSet<_>>();let entity=entity_terms(req,body);let entity_matches=entity.intersection(&fields).chain(entity.intersection(&source_terms)).cloned().collect::<BTreeSet<_>>();
 let literal=predicates.intersection(&source_terms).cloned().collect::<BTreeSet<_>>();let senses=req["acquiredVerbSenseCandidates"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|s|source_senses.contains_key(*s)).map(str::to_owned).collect::<BTreeSet<_>>();if literal.is_empty()&&senses.is_empty(){continue;}
 let mut lexical_witnesses=vec![];for sense in &senses{if !concepts.contains_key(sense){let concept=match bank.original_concept(sense,c){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>continue};concepts.insert(sense.clone(),concept);}
 lexical_witnesses.push(json!({"actualSharedOriginalVerbConcept":concepts[sense],"actualOriginalSourceRoleTerms":source_senses[sense],"actualOriginalSourceTermEvidence":source_senses[sense].iter().map(|t|json!({"term":t,"evidence":terms[t]})).collect::<Vec<_>>(),"actualOriginalRequirementPredicateForms":predicates,"actualContextualSenseIdentityEstablished":false}));}
 let source_aliases=if !lexical_witnesses.is_empty(){predicates.clone()}else{BTreeSet::new()};let mut bound_terms=words(p.declaration.entry["symbol"].as_str().unwrap_or(""));bound_terms.extend(entity_matches.iter().cloned());bound_terms.extend(literal.iter().cloned());let contracts=match objective_contracts(owned,objective,req,&bound_terms,&source_aliases,&observations,&mut child,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"actualOriginalTypedRequirementContractUnresolved":e})};let contradicted=contracts["actualOriginalRequirementSourceContradictions"].as_array().is_some_and(|v|!v.is_empty());let contract_match=contracts["actualOriginalRequirementSourceMatches"].as_array().is_some_and(|v|!v.is_empty());let authored_matches=assertions.iter().filter(|r|r["actualOriginalSourceAssertionAssessment"]["matched"]==true).count();
 let interventions=if !entity_matches.is_empty(){intervention(owned,&entity,&observations,&mut child,c)?}else{vec![]};
 // Exact source-authored semantic role evidence is still a hypothesis,
 // but a nonliteral role must have original entity or contract grounding
 // and actual source behavior rather than a synonym match alone.
 let actual_behavior=contract_match||authored_matches>0||!interventions.is_empty();
 let grounded=!contradicted&&actual_behavior&&(contract_match||!entity_matches.is_empty())&&(!literal.is_empty()||!lexical_witnesses.is_empty());
 let rating=literal.len()*90+lexical_witnesses.len().min(4)*50+entity_matches.len()*70+authored_matches.min(4)*25+interventions.len().min(4)*40+usize::from(contract_match)*240;
 let alignment=json!({"actualOriginalRequirementClauseId":id,"actualOriginalSourceRoot":owned.root,"actualSourceProgramDigest":p.program_digest,"actualSourceRolePredicateLiteralMatches":literal,"actualSourceRoleSharedAcquiredVerbConceptWitnesses":lexical_witnesses,"actualOriginalEntityRoleMatches":entity_matches,"actualOriginalSourceAuthoredAssertionSupportIds":assertions.iter().filter(|a|a["actualOriginalSourceAssertionAssessment"]["matched"]==true).map(|a|a["actualOriginalAuthoredAssertion"]["id"].clone()).collect::<Vec<_>>(),"actualSourceDerivedSingleEntityRoleInterventions":interventions,"actualOriginalTypedRequirementContractAssessment":contracts,"actualOriginalSourceRoleCandidateGroundedForConstruction":grounded,"actualExplicitOriginalRequirementContradictedBySource":contradicted,"candidateRoleRankingScore":rating,"actualOriginalRequiredBehaviorEstablished":false,"actualIndependentWholeGoalOracleValuesOpened":false});if grounded{eligible+=1;}mapped.insert((id,owned.root.clone(),p.program_digest.clone()),alignment);}
 profiles.push(json!({"actualOriginalSourceEntry":p.declaration.entry,"actualOriginalSourceRoot":owned.root,"actualNativeSourceProgramDigest":p.program_digest,"actualAttachedOriginalSourceDocumentation":source_docs,"actualOriginalAuthoredAssertionExtraction":extraction,"actualOriginalSourceAuthoredAssertionChecks":assertions,"actualOriginalSourceQualifiedAssertionCount":assertions.iter().filter(|a|a["actualOriginalSourceAssertionAssessment"]["matched"]==true).count(),"actualCandidateRequirementAlignmentsGrounded":eligible}));processed+=1;child.memory(&json!({"profiles":profiles,"alignments":mapped.values().collect::<Vec<_>>()}))?;}
 Ok(())})();
 b.settle_investigation(&child)?;let pending=match scan{Ok(())=>false,Err(e)if e.starts_with("E_RESOURCE")=>true,Err(e)=>return Err(e)};
 Ok((mapped,json!({"actualSourceSemanticRoleProfiles":profiles,"actualProfiledOriginalSourceCount":processed,"actualOriginalSourceRoleCount":catalog.len(),"actualOriginalSourceSemanticAcquisitionPending":pending,"actualAcquiredOriginalLexicalSourceAvailable":lexical_available,"actualSourceRoleMeaningFullyEstablished":false,"actualIndependentOriginalGoalLabelsOpened":false,"externalEffectsAuthorized":false})))
}
