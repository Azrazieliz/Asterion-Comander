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
/// Immutable original-file inventory: one source row per exact path. A
/// duplicated source path is ambiguous rather than whatever happened to
/// occur first. Parsing documentation for one file yields every original
/// function's exact comment range, not a reparse per callable.
struct OriginalRows<'a>{rows:BTreeMap<(String,String),Option<&'a Value>>}
impl<'a> OriginalRows<'a>{
 fn new(snapshots:&BTreeMap<String,&'a Value>)->Self{let mut rows=BTreeMap::new();for(root,snapshot)in snapshots{let snapshot=*snapshot;for row in snapshot["files"].as_array().into_iter().flatten(){let Some(path)=row["path"].as_str()else{continue;};let key=(root.clone(),path.to_owned());if rows.insert(key.clone(),Some(row)).is_some(){rows.insert(key,None);}}}Self{rows}}
 fn get(&self,root:&str,path:&str)->Option<&'a Value>{self.rows.get(&(root.to_owned(),path.to_owned())).and_then(|r|*r)}
}
#[derive(Clone)]
struct DocRanges{digest:String,exact:bool,ranges:BTreeMap<String,Vec<(usize,usize,&'static str)>>}
fn doc_range_index(source:&str,language:&str,pin:Option<&Value>,memory:u64)->DocRanges{
 let digest=hash(source);let exact=pin.is_none_or(|p|p==&json!(digest));let mut ranges=BTreeMap::<String,Vec<(usize,usize,&'static str)>>::new();let mut names=BTreeSet::new();let mut duplicate=BTreeSet::new();
 if !exact{return DocRanges{digest,exact,ranges};}
 if language=="rust"&&(source.len()as u64).saturating_mul(64)<=memory{
  if let Ok(ast)=syn::parse_file(source){use syn::spanned::Spanned;for item in ast.items{if let syn::Item::Fn(f)=item{let symbol=f.sig.ident.to_string();if !names.insert(symbol.clone()){duplicate.insert(symbol.clone());}for a in &f.attrs{if !a.path().is_ident("doc"){continue;}let range=a.span().byte_range();ranges.entry(symbol.clone()).or_default().push((range.start,range.end,"exact-rust-function-doc-attribute"));}}}}
 }else if language=="python"{
  if let Ok(ast)=super::super::super::python_syntax::module(source,memory){
   let lines=super::super::super::python_syntax::line_starts(source);
   let offset=|line:&Value,column:&Value|line.as_u64().and_then(|n|n.checked_sub(1)).and_then(|n|lines.get(n as usize)).and_then(|n|column.as_u64().and_then(|col|n.checked_add(col as usize)));
   for f in ast["body"].as_array().into_iter().flatten().filter(|n|n["_type"]=="FunctionDef"){let Some(symbol)=f["name"].as_str()else{continue;};if !names.insert(symbol.to_owned()){duplicate.insert(symbol.to_owned());}
    if let Some(first)=f["body"].as_array().and_then(|v|v.first()).filter(|n|n["_type"]=="Expr"&&n["value"]["_type"]=="Constant"&&n["value"]["value"].is_string()){
     if let Some((a,z))=offset(&first["lineno"],&first["col_offset"]).zip(offset(&first["end_lineno"],&first["end_col_offset"])){ranges.entry(symbol.into()).or_default().push((a,z,"exact-python-function-leading-docstring"));}
    }
   }
  }
 }
 for symbol in duplicate{ranges.remove(&symbol);}
 DocRanges{digest,exact,ranges}
}
struct DocCache{rows:BTreeMap<(String,String,String),(DocRanges,u64,u64)>,retained:u64,clock:u64,cap:u64}
impl DocCache{
 fn new(cap:u64)->Self{Self{rows:BTreeMap::new(),retained:0,clock:0,cap}}
 fn exact_ranges(&mut self,root:&str,path:&str,language:&str,source:&str,pin:Option<&Value>,memory:u64,symbol:&str)->(String,bool,Vec<(usize,usize,&'static str)>){
  let key=(root.to_owned(),path.to_owned(),language.to_owned());self.clock=self.clock.saturating_add(1);
  if let Some((index,_,last))=self.rows.get_mut(&key){*last=self.clock;return(index.digest.clone(),index.exact,index.ranges.get(symbol).cloned().unwrap_or_default());}
  let index=doc_range_index(source,language,pin,memory);let result=(index.digest.clone(),index.exact,index.ranges.get(symbol).cloned().unwrap_or_default());
  let charge=index.ranges.iter().map(|(name,rows)|name.len()as u64+256+rows.len()as u64*96).sum::<u64>().saturating_add(path.len()as u64+language.len()as u64+root.len()as u64+512);
  if charge<=self.cap{while self.retained.saturating_add(charge)>self.cap{let Some(old)=self.rows.iter().min_by_key(|(_,(_,_,clock))|*clock).map(|(k,_)|k.clone())else{break;};if let Some((_,bytes,_))=self.rows.remove(&old){self.retained=self.retained.saturating_sub(bytes);}}
   self.retained=self.retained.saturating_add(charge);self.rows.insert(key,(index,charge,self.clock));
  }
  result
 }
}
fn doc_row(path:&str,source:&str,source_sha:&str,a:usize,z:usize,kind:&str)->Option<Value>{let text=source.get(a..z)?;if text.trim().is_empty(){return None;}Some(json!({"actualSourcePath":path,"actualSourceSha256":source_sha,"actualSourceSpan":[a,z],"actualDocumentationText":text,"actualAttachedSourceEvidenceKind":kind,"actualSourceCommentMeaningEstablished":false}))}
fn docs(owned:&Owned,rows:&OriginalRows,cache:&mut DocCache,memory:u64)->Vec<Value>{
 let p=&owned.port;
 let Some(path)=p.declaration.entry["path"].as_str()else{return vec![];};let Some(symbol)=p.declaration.entry["symbol"].as_str()else{return vec![];};
 let Some(row)=rows.get(&owned.root,path)else{return vec![];};let Some(source)=row["source"].as_str()else{return vec![];};
 let(source_sha,exact,ranges)=cache.exact_ranges(&owned.root,path,&p.declaration.language,source,row.get("sha256"),memory,symbol);if !exact{return vec![];}
 let mut out=ranges.into_iter().filter_map(|(a,z,kind)|doc_row(path,source,&source_sha,a,z,kind)).collect::<Vec<_>>();
 // Other declarations retain only directly attached original comments.
 if out.is_empty(){if let Some(a)=p.declaration.indexed["sourceSpan"][0].as_u64().map(|n|n as usize){if let Some(before)=source.get(..a){
  let trimmed=before.trim_end();let end=trimmed.len();if trimmed.ends_with("*/"){if let Some(start)=trimmed.rfind("/**"){if let Some(row)=doc_row(path,source,&source_sha,start,end,"contiguous-original-declaration-doc-comment"){out.push(row);}}}
  else{let mut start=end;for line in trimmed.split_inclusive('\n').rev(){let t=line.trim();if t.starts_with("///")||t.starts_with("// ")||t.starts_with("# "){start=start.saturating_sub(line.len());}else{break;}}
   if start<end{if let Some(row)=doc_row(path,source,&source_sha,start,end,"contiguous-original-declaration-line-comment"){out.push(row);}}
  }
 }}}
 out
}
fn add_terms(text:&str,kind:&str,origin:&Value,out:&mut BTreeMap<String,Vec<Value>>){
 let mut pin=origin.clone();if let Some(fields)=pin.as_object_mut(){for k in ["actualDocumentationText","literalFixtureBindings","input","expected"]{fields.remove(k);}}
 for term in words(text){out.entry(term).or_default().push(json!({"actualRoleTermEvidenceKind":kind,"actualOriginalSourceEvidence":pin}));}
}
fn forms(word:&str,model:&control_language_structure::StructureModel)->BTreeSet<String>{let mut result=BTreeSet::from([word.to_owned()]);if let Some(semantic)=&model.semantic{result.extend(semantic.lemmas(word).into_iter().map(|s|s.to_lowercase()));}result.retain(|v|!v.is_empty());result}
fn entity_terms(req:&Value,body:&Value)->BTreeSet<String>{let ids=req["directEntityRoleCandidates"].as_array().into_iter().flatten().filter_map(Value::as_str).collect::<BTreeSet<_>>();body["entityRoleHypotheses"].as_array().into_iter().flatten().filter(|r|r["roleId"].as_str().is_some_and(|id|ids.contains(id))).flat_map(|r|r["sourceHeadForms"].as_array().into_iter().flatten().chain(r["compoundSourceRole"].as_array().into_iter().flatten())).filter_map(Value::as_str).flat_map(words).collect()}
struct ObservationCache{rows:BTreeMap<String,(Value,u64,u64)>,retained:u64,clock:u64,cap:u64,hits:u64,observed:u64}
impl ObservationCache{
 fn new(cap:u64)->Self{Self{rows:BTreeMap::new(),retained:0,clock:0,cap,hits:0,observed:0}}
 fn get(&mut self,key:&str)->Option<Value>{self.clock=self.clock.saturating_add(1);let (value,_,last)=self.rows.get_mut(key)?;*last=self.clock;self.hits=self.hits.saturating_add(1);let mut result=value.clone();result["actualExactEarlierPureSourceObservationReused"]=json!(true);Some(result)}
 fn remember(&mut self,key:String,value:&Value)->R<()>{self.observed=self.observed.saturating_add(1);let size=match control_perception_core::resource::resident_bytes(value){Ok(bytes)=>bytes,Err(e)if e.starts_with("E_RESOURCE")=>return Ok(()),Err(e)=>return Err(e)}.saturating_add(key.len()as u64).saturating_add(512);if size>self.cap{return Ok(());}while self.retained.saturating_add(size)>self.cap{let Some(old)=self.rows.iter().min_by_key(|(_,(_,_,clock))|*clock).map(|(k,_)|k.clone())else{break;};if let Some((_,bytes,_))=self.rows.remove(&old){self.retained=self.retained.saturating_sub(bytes);}}
  self.clock=self.clock.saturating_add(1);self.retained=self.retained.saturating_add(size);self.rows.insert(key,(value.clone(),size,self.clock));Ok(())}
 fn receipt(&self)->Value{json!({"actualUniqueNativeSourceObservations":self.observed,"actualReusedExactEarlierPureObservations":self.hits,"actualRetainedObservationBytes":self.retained,"actualPhysicalObservationCacheAllowance":self.cap,"actualReuseNotIndependentNewExecution":true})}
}
struct RequirementRole<'a>{row:&'a Value,id:u64,predicates:BTreeSet<String>,entity:BTreeSet<String>,senses:BTreeSet<String>}
struct RequirementRoleIndex<'a>{roles:Vec<RequirementRole<'a>>,literal:BTreeMap<String,Vec<usize>>,concept:BTreeMap<String,Vec<usize>>}
impl<'a> RequirementRoleIndex<'a>{
 fn new(body:&'a Value)->Self{let mut value=Self{roles:vec![],literal:BTreeMap::new(),concept:BTreeMap::new()};for row in body["originalRequirementNodes"].as_array().into_iter().flatten(){if row["negativeDirectiveSignal"]==true{continue;}let Some(id)=row["sourceClauseId"].as_u64()else{continue;};let predicates=row["candidatePredicateForms"].as_array().into_iter().flatten().filter_map(Value::as_str).flat_map(words).collect::<BTreeSet<_>>();let entity=entity_terms(row,body);let senses=row["acquiredVerbSenseCandidates"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_owned).collect::<BTreeSet<_>>();let i=value.roles.len();for term in &predicates{value.literal.entry(term.clone()).or_default().push(i);}for sense in &senses{value.concept.entry(sense.clone()).or_default().push(i);}value.roles.push(RequirementRole{row,id,predicates,entity,senses});}value}
 fn candidates(&self,terms:&BTreeSet<String>,senses:&BTreeMap<String,BTreeSet<String>>)->BTreeSet<usize>{let mut out=BTreeSet::new();for t in terms{out.extend(self.literal.get(t).into_iter().flatten().copied());}for sense in senses.keys(){out.extend(self.concept.get(sense).into_iter().flatten().copied());}out}
}
fn source_observe(owned:&Owned,input:&Value,b:&mut Budget,cache:&mut ObservationCache,c:&AtomicBool)->R<Option<Value>>{let p=&owned.port;if !source_projection::matches(&p.signature["inputProjection"],input)?{return Ok(None);}if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source observation".into());}let key=input.to_string();if let Some(value)=cache.get(&key){b.spend(1,1)?;return Ok(Some(value));}match b.run(&p.program,input,c){Ok(actual)if source_projection::matches_value_shape(&p.signature["returnProjection"]["shape"],&actual["output"])?=>{let row=json!({"input":input,"state":"observed-completion","output":actual["output"],"actualNativeSourceReceipt":actual["receipt"]});cache.remember(key,&row)?;Ok(Some(row))},Ok(_)=>Ok(None),Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")=>Err(e),Err(_)=>Ok(None)}}
fn authored_behavior(owned:&Owned,snapshot:&Value,memory:u64,b:&mut Budget,cache:&mut ObservationCache,c:&AtomicBool)->R<(Vec<Value>,Vec<Value>,Value)>{
 let p=&owned.port;let (rows,profile)=match authored::discover(snapshot,&p.declaration.entry,&p.actual_source_binding["originalEntryBinding"],memory,c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(e)=>return Ok((vec![],vec![],json!({"actualOriginalAuthoredSourceBehaviorUnresolved":e})))};
 let mut results=vec![];let mut observations=vec![];let mut seen=BTreeMap::<String,Value>::new();for row in rows{b.spend(1,1)?;let e=&row["evidence"];let input=&e["input"];let actual=if let Some(x)=seen.get(&input.to_string()){x.clone()}else{let Some(actual)=source_observe(owned,input,b,cache,c)?else{continue;};seen.insert(input.to_string(),actual.clone());observations.push(actual.clone());actual};
 let assessment=authored::assess(e,&actual);results.push(json!({"actualOriginalAuthoredAssertion":row,"actualOriginalSourceObservation":actual,"actualOriginalSourceAssertionAssessment":assessment}));}
 Ok((results,observations,profile))
}
fn witness(shape:&Value,rule:&Value,seed:usize,b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{let Some(x)=boundary_value(shape,seed,0)else{return Ok(None);};let Some(conditions)=rule["contract"]["conditions"].as_array()else{return Ok(None);};contract::construct_condition_witness(shape,conditions,None,seed as u64,x,|t,i|boundary_value(t,i as usize,0),b,c)}
fn objective_contracts(owned:&Owned,objective:&str,req:&Value,source_terms:&BTreeSet<String>,semantic_aliases:&BTreeSet<String>,observations:&[Value],b:&mut Budget,cache:&mut ObservationCache,c:&AtomicBool)->R<Value>{
 let p=&owned.port;let mut entry=p.declaration.entry.clone();entry["discoveredSourceRoleTokens"]=json!(source_terms.union(semantic_aliases).cloned().collect::<BTreeSet<_>>());let shape=&p.signature["inputProjection"]["shape"];let output=&p.signature["returnProjection"]["shape"];let pred=req["predicateSpan"].as_array().and_then(|v|Some((v.first()?.as_u64()?,v.get(1)?.as_u64()?)));
 let rules=contract::derive(objective,&entry,&p.signature["inputProjection"])?.into_iter().filter(|r|{let a=r["contract"]["sourceSpan"][0].as_u64();let z=r["contract"]["sourceSpan"][1].as_u64();pred.is_some_and(|(x,y)|a.is_some_and(|a|a<=x)&&z.is_some_and(|z|z>=y))&&r["contract"].get("expectedReferenceObservation").is_none()&&r["contract"].get("expectedSourceException").is_none()&&contract::expected_matches_shape(r,output)}).collect::<Vec<_>>();
 let mut matches=vec![];let mut failed=vec![];let mut exercised=BTreeSet::new();for rule in &rules{let mut actuals=observations.iter().filter(|r|contract::covers(rule,&r["input"])).cloned().collect::<Vec<_>>();let mut seen=actuals.iter().map(|r|r["input"].to_string()).collect::<BTreeSet<_>>();for seed in 0..4{if let Some(input)=witness(shape,rule,seed,b,c)?{if seen.insert(input.to_string()){if let Some(row)=source_observe(owned,&input,b,cache,c)?{actuals.push(row);}}}}for row in actuals{let Some(expected)=contract::expected_for_input(rule,&row["input"])else{continue;};let case=json!({"actualOriginalRequirementContract":rule,"actualIndependentlyDerivedOriginalExpectedValue":expected,"actualOriginalSourceObservation":row,"actualRequiredOutcomeMatched":expected==row["output"]});exercised.insert(rule["id"].to_string());if expected==row["output"]{matches.push(case);}else{failed.push(case);}}}
 Ok(json!({"actualOriginalRequirementRules":rules,"actualOriginalRequirementRulesExercised":exercised.len(),"actualOriginalRequirementSourceMatches":matches,"actualOriginalRequirementSourceContradictions":failed,"actualOriginalRequirementMeaningIndependentlyEstablished":false}))
}
fn intervention(owned:&Owned,entity:&BTreeSet<String>,observations:&[Value],b:&mut Budget,cache:&mut ObservationCache,c:&AtomicBool)->R<Vec<Value>>{
 let shape=&owned.port.signature["inputProjection"]["shape"];let Some(fields)=shape["fields"].as_object()else{return Ok(vec![]);};let baseline=if let Some(row)=observations.first(){Some(row.clone())}else{let mut found=None;for seed in 0..4{if let Some(input)=boundary_value(shape,seed,0){if let Some(row)=source_observe(owned,&input,b,cache,c)?{found=Some(row);break;}}}found};let Some(baseline)=baseline else{return Ok(vec![]);};let mut evidence=vec![];
 for(k,t)in fields{if entity.is_disjoint(&words(k)){continue;}for seed in 0..5{let Some(next)=boundary_value(t,seed,0)else{continue;};if baseline["input"].get(k)==Some(&next){continue;}let mut input=baseline["input"].clone();input[k]=next;let Some(changed)=source_observe(owned,&input,b,cache,c)?else{continue;};if changed["output"]!=baseline["output"]{evidence.push(json!({"actualOriginalEntityInputRole":k,"actualUnchangedOtherOriginalInputFields":true,"actualOriginalBaselineSourceObservation":baseline,"actualSingleRoleChangedSourceObservation":changed,"actualOriginalSourceOutputInfluenced":true,"actualRequestedMeaningIndependentlyEstablished":false}));break;}}}Ok(evidence)
}
/// Targeted acquisition only, preserving exact source/lexical identities and
/// spending at most a fraction of the existing whole-project native grant.
pub(super) fn discover(q:&Value,objective:&str,root:&str,body:&Value,catalog:&[Owned],model:&control_language_structure::StructureModel,b:&mut Budget,c:&AtomicBool)->R<(Alignment,Value)>{
 let snapshots=source_snapshots(q,root);let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(192<<20);let original_rows=OriginalRows::new(&snapshots);let mut doc_cache=DocCache::new(memory/32);let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let lexical_available=memory/4>=control_language_structure::lexical_knowledge::minimum_verification_memory().unwrap_or(u64::MAX);
 let mut child=match b.investigation_slice(8){Ok(v)=>v,Err(_)=>return Ok((Alignment::new(),json!({"actualSourceRoleAcquisitionResourcePending":true})))};
 let requirement_index=RequirementRoleIndex::new(body);let mut retained_extent=4096u64;
 let mut mapped=Alignment::new();let mut profiles=vec![];let mut lexical_cache=BTreeMap::<String,BTreeMap<String,usize>>::new();let mut concepts=BTreeMap::<String,Value>::new();let mut processed=0usize;
 let scan=(||->R<()>{for owned in catalog{if c.load(Ordering::Acquire){return Err("E_CANCELLED: native source semantic role acquisition".into());}child.spend(1,1)?;let p=&owned.port;let Some(snapshot)=snapshots.get(&owned.root).copied()else{continue;};let source_docs=docs(owned,&original_rows,&mut doc_cache,memory/4);let mut terms=BTreeMap::<String,Vec<Value>>::new();let origin=json!({"actualSourceEntry":p.declaration.entry,"actualOriginalSourceClosure":p.actual_source_binding["actualSourceClosure"],"actualNativeProgramDigest":p.program_digest});add_terms(p.declaration.entry["symbol"].as_str().unwrap_or(""),"original-callable-name",&origin,&mut terms);for doc in &source_docs{add_terms(doc["actualDocumentationText"].as_str().unwrap_or(""),"exact-attached-source-documentation",doc,&mut terms);}
 let mut observation_cache=ObservationCache::new(memory/32);
 let (assertions,observations,extraction)=authored_behavior(owned,snapshot,memory/4,&mut child,&mut observation_cache,c)?;for a in &assertions{if a["actualOriginalSourceAssertionAssessment"]["matched"]==true{let e=&a["actualOriginalAuthoredAssertion"]["evidence"];add_terms(e["testSymbol"].as_str().unwrap_or(""),"separately-executed-original-authored-assertion-role",e,&mut terms);}}
 let source_terms=terms.keys().cloned().collect::<BTreeSet<_>>();let fields=p.signature["inputProjection"]["shape"]["fields"].as_object().into_iter().flatten().chain(p.signature["returnProjection"]["shape"]["fields"].as_object().into_iter().flatten()).flat_map(|(k,_)|words(k)).collect::<BTreeSet<_>>();let mut source_senses=BTreeMap::<String,BTreeSet<String>>::new();
 if lexical_available{for term in &source_terms{for lemma in forms(term,model){if !lexical_cache.contains_key(&lemma){child.spend(1,1)?;let senses=match bank.original_candidates(&lemma,"v",c){Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>BTreeMap::new()};lexical_cache.insert(lemma.clone(),senses);}for sense in lexical_cache[&lemma].keys(){source_senses.entry(sense.clone()).or_default().insert(term.clone());}}}}
 let mut eligible=0usize;for i in requirement_index.candidates(&source_terms,&source_senses){
 let role=&requirement_index.roles[i];let req=role.row;let id=role.id;let predicates=&role.predicates;let entity=&role.entity;
 let entity_matches=entity.intersection(&fields).chain(entity.intersection(&source_terms)).cloned().collect::<BTreeSet<_>>();
 let literal=predicates.intersection(&source_terms).cloned().collect::<BTreeSet<_>>();let senses=role.senses.iter().filter(|s|source_senses.contains_key(*s)).cloned().collect::<BTreeSet<_>>();if literal.is_empty()&&senses.is_empty(){continue;}
 let mut lexical_witnesses=vec![];for sense in &senses{if !concepts.contains_key(sense){let concept=match bank.original_concept(sense,c){Ok(Some(v))=>v,Ok(None)=>continue,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>continue};concepts.insert(sense.clone(),concept);}
 lexical_witnesses.push(json!({"actualSharedOriginalVerbConcept":concepts[sense],"actualOriginalSourceRoleTerms":source_senses[sense],"actualOriginalSourceTermEvidence":source_senses[sense].iter().map(|t|json!({"term":t,"evidence":terms[t]})).collect::<Vec<_>>(),"actualOriginalRequirementPredicateForms":predicates,"actualContextualSenseIdentityEstablished":false}));}
 let source_aliases=if !lexical_witnesses.is_empty(){(*predicates).clone()}else{BTreeSet::new()};let mut bound_terms=words(p.declaration.entry["symbol"].as_str().unwrap_or(""));bound_terms.extend(entity_matches.iter().cloned());bound_terms.extend(literal.iter().cloned());let contracts=match objective_contracts(owned,objective,req,&bound_terms,&source_aliases,&observations,&mut child,&mut observation_cache,c){Ok(v)=>v,Err(e)if e.starts_with("E_RESOURCE")||e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>json!({"actualOriginalTypedRequirementContractUnresolved":e})};let contradicted=contracts["actualOriginalRequirementSourceContradictions"].as_array().is_some_and(|v|!v.is_empty());let contract_match=contracts["actualOriginalRequirementSourceMatches"].as_array().is_some_and(|v|!v.is_empty());let authored_matches=assertions.iter().filter(|r|r["actualOriginalSourceAssertionAssessment"]["matched"]==true).count();
 let interventions=if !entity_matches.is_empty(){intervention(owned,entity,&observations,&mut child,&mut observation_cache,c)?}else{vec![]};
 // Exact source-authored semantic role evidence is still a hypothesis,
 // but a nonliteral role must have original entity or contract grounding
 // and actual source behavior rather than a synonym match alone.
 let actual_behavior=contract_match||authored_matches>0||!interventions.is_empty();
 let grounded=!contradicted&&actual_behavior&&(contract_match||!entity_matches.is_empty())&&(!literal.is_empty()||!lexical_witnesses.is_empty());
 let rating=literal.len()*90+lexical_witnesses.len().min(4)*50+entity_matches.len()*70+authored_matches.min(4)*25+interventions.len().min(4)*40+usize::from(contract_match)*240;
 let alignment=json!({"actualOriginalRequirementClauseId":id,"actualOriginalSourceRoot":owned.root,"actualSourceProgramDigest":p.program_digest,"actualSourceRolePredicateLiteralMatches":literal,"actualSourceRoleSharedAcquiredVerbConceptWitnesses":lexical_witnesses,"actualOriginalEntityRoleMatches":entity_matches,"actualOriginalSourceAuthoredAssertionSupportIds":assertions.iter().filter(|a|a["actualOriginalSourceAssertionAssessment"]["matched"]==true).map(|a|a["actualOriginalAuthoredAssertion"]["id"].clone()).collect::<Vec<_>>(),"actualSourceDerivedSingleEntityRoleInterventions":interventions,"actualOriginalTypedRequirementContractAssessment":contracts,"actualOriginalSourceRoleCandidateGroundedForConstruction":grounded,"actualExplicitOriginalRequirementContradictedBySource":contradicted,"candidateRoleRankingScore":rating,"actualOriginalRequiredBehaviorEstablished":false,"actualIndependentWholeGoalOracleValuesOpened":false});if grounded{eligible+=1;}let key=(id,owned.root.clone(),p.program_digest.clone());let charge=control_perception_core::resource::resident_bytes(&alignment)?.saturating_add(512);let old=mapped.get(&key).map(control_perception_core::resource::resident_bytes).transpose()?.map_or(0,|v|v.saturating_add(512));let next=retained_extent.saturating_sub(old).saturating_add(charge);
 if next.saturating_add(doc_cache.retained).saturating_add(observation_cache.retained).saturating_mul(2)>child.memory_limit(){return Err("E_RESOURCE: native requirement source role evidence needs renewed memory".into());}retained_extent=next;mapped.insert(key,alignment);}
 let profile=json!({"actualOriginalSourceEntry":p.declaration.entry,"actualOriginalSourceRoot":owned.root,"actualNativeSourceProgramDigest":p.program_digest,"actualAttachedOriginalSourceDocumentation":source_docs,"actualOriginalAuthoredAssertionExtraction":extraction,"actualOriginalSourceAuthoredAssertionChecks":assertions,"actualOriginalSourceQualifiedAssertionCount":assertions.iter().filter(|a|a["actualOriginalSourceAssertionAssessment"]["matched"]==true).count(),"actualCandidateRequirementAlignmentsGrounded":eligible,"actualOriginalSourceObservationReuse":observation_cache.receipt()});
 let next=retained_extent.saturating_add(control_perception_core::resource::resident_bytes(&profile)?).saturating_add(512);if next.saturating_add(doc_cache.retained).saturating_add(observation_cache.retained).saturating_mul(2)>child.memory_limit(){return Err("E_RESOURCE: native source role profile needs renewed memory".into());}retained_extent=next;profiles.push(profile);processed+=1;}
 Ok(())})();
 b.settle_investigation(&child)?;let pending=match scan{Ok(())=>false,Err(e)if e.starts_with("E_RESOURCE")=>true,Err(e)=>return Err(e)};
 Ok((mapped,json!({"actualSourceSemanticRoleProfiles":profiles,"actualProfiledOriginalSourceCount":processed,"actualOriginalSourceRoleCount":catalog.len(),"actualOriginalSourceSemanticAcquisitionPending":pending,"actualAcquiredOriginalLexicalSourceAvailable":lexical_available,"actualSourceRoleMeaningFullyEstablished":false,"actualIndependentOriginalGoalLabelsOpened":false,"externalEffectsAuthorized":false})))
}
