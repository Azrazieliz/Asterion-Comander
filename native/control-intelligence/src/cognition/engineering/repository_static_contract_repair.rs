//! Static countermodel construction for source-owned typed functional
//! contracts. A normalized original computation and documentary expectation
//! are compared without invoking the original program, an executable VM, or
//! a candidate. Unsupported semantics stay unresolved. The original source
//! rules alone author replacement behavior; countermodels justify which
//! existing source bodies are candidates for correction.
use super::super::super::{digest,nonempty,source_port_inventory,source_projection,repository_semantic_search,whole_project_goal,transfer_learning::Budget};
use serde_json::{json,Value};
use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};

fn hash(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn exact_scalar_comparable(a:&Value,z:&Value)->bool{
 (a.is_null()&&z.is_null())||(a.is_boolean()&&z.is_boolean())||
 (a.as_i64().is_some()&&z.as_i64().is_some())||
 (a.as_str().is_some_and(str::is_ascii)&&z.as_str().is_some_and(str::is_ascii))
}
/// Conservative static constant reduction of a normalized original term.
/// Do not invoke the source runtime or turn an unknown operation into a value.
/// Returning None means no exact static result was established.
fn reduce(node:&Value,input:&Value,env:&BTreeMap<String,Value>,functions:&Value,b:&mut Budget,c:&AtomicBool,depth:usize)->Result<Option<Value>,String>{
 if c.load(Ordering::Acquire){return Err("E_CANCELLED: static original contract countermodel".into());}
 if depth>256{return Ok(None);}b.spend(1,1)?;
 let next=depth+1;
 macro_rules! child {($value:expr)=>{reduce($value,input,env,functions,b,c,next)}}
 let result=match node["op"].as_str(){
  Some("const")=>node.get("value").cloned(),
  Some("input")=>input.pointer(node["path"].as_str().unwrap_or("")).cloned(),
  Some("var")=>node["name"].as_str().and_then(|n|env.get(n)).cloned(),
  Some("let")=>{let Some(rows)=node["bindings"].as_array()else{return Ok(None);};let mut scope=env.clone();for row in rows{let Some(name)=row["name"].as_str()else{return Ok(None);};let Some(value)=reduce(&row["value"],input,&scope,functions,b,c,next)?else{return Ok(None);};scope.insert(name.to_owned(),value);}reduce(&node["body"],input,&scope,functions,b,c,next)?},
  Some("call")=>{let Some(name)=node["name"].as_str()else{return Ok(None);};let Some(f)=functions.get(name)else{return Ok(None);};let Some(params)=f["parameters"].as_array()else{return Ok(None);};let Some(args)=node["args"].as_array().filter(|v|v.len()==params.len())else{return Ok(None);};let mut scope=BTreeMap::new();for(param,arg)in params.iter().zip(args){let Some(name)=param.as_str()else{return Ok(None);};let Some(value)=reduce(arg,input,env,functions,b,c,next)?else{return Ok(None);};scope.insert(name.to_owned(),value);}reduce(&f["body"],input,&scope,functions,b,c,next)?},
  Some("get") if node.get("default").is_none()=>{let Some(base)=child!(&node["value"])?else{return Ok(None);};base.pointer(node["path"].as_str().unwrap_or("")).cloned()},
  Some("record")=>{let Some(fields)=node["fields"].as_object()else{return Ok(None);};let mut row=serde_json::Map::new();for(key,expr)in fields{let Some(value)=child!(expr)?else{return Ok(None);};row.insert(key.clone(),value);}Some(Value::Object(row))},
  Some("array")=>{let Some(items)=node["items"].as_array()else{return Ok(None);};let mut out=Vec::new();for expr in items{let Some(v)=child!(expr)?else{return Ok(None);};out.push(v);}Some(json!(out))},
  Some("if")=>{let Some(condition)=child!(&node["condition"])?.and_then(|v|v.as_bool())else{return Ok(None);};child!(&node[if condition{"then"}else{"else"}])?},
  Some("not")=>child!(&node["value"])?.and_then(|v|v.as_bool()).map(|v|json!(!v)),
  Some("and"|"or")=>{let and=node["op"]=="and";let Some(items)=node["items"].as_array()else{return Ok(None);};let mut value=and;for item in items{let Some(v)=child!(item)?.and_then(|v|v.as_bool())else{return Ok(None);};if and&&!v||!and&&v{value=v;break;}}Some(json!(value))},
  Some("integer")=>{let Some(args)=node["args"].as_array()else{return Ok(None);};let mut values=Vec::new();for arg in args{let Some(v)=child!(arg)?.and_then(|v|v.as_i64())else{return Ok(None);};values.push(v);}
   let value=match (node["operator"].as_str(),values.as_slice()){
    (Some("add"),[a,z])=>a.checked_add(*z),(Some("sub"),[a,z])=>a.checked_sub(*z),(Some("mul"),[a,z])=>a.checked_mul(*z),
    // Native source division/remainder and bit-width policies may differ
    // from a language's operators. Leave these unresolved here.
    _=>None};value.map(|n|json!(n))
  },
  Some("range")=>{
   let (Some(a),Some(z))=(child!(&node["start"])?.and_then(|v|v.as_i64()),child!(&node["end"])?.and_then(|v|v.as_i64()))else{return Ok(None);};
   if z<a||node.get("step").is_some(){return Ok(None);}
   let mut out=Vec::new();for n in a..z{b.spend(1,1)?;out.push(json!(n));}Some(json!(out))
  },
  Some("map"|"filter"|"fold")=>{
   let Some(values)=child!(&node["value"])?else{return Ok(None);};let Some(items)=values.as_array()else{return Ok(None);};
   let op=node["op"].as_str().unwrap();let item=node["itemName"].as_str().unwrap_or("item");let index=node["indexName"].as_str().unwrap_or("index");let accum=node["accumulatorName"].as_str().unwrap_or("acc");
   if item==index||op=="fold"&&(accum==item||accum==index){return Ok(None);}
   let mut result=if op=="fold"{let Some(initial)=child!(&node["initial"])?else{return Ok(None);};initial}else{json!([])};
   for(i,value)in items.iter().enumerate(){b.spend(1,1)?;let mut local=env.clone();local.insert(item.into(),value.clone());local.insert(index.into(),json!(i));
    if op=="fold"{local.insert(accum.into(),result.clone());}
    let Some(next_value)=reduce(&node["body"],input,&local,functions,b,c,next)?else{return Ok(None);};
    if op=="fold"{result=next_value;}else if op=="filter"{let Some(keep)=next_value.as_bool()else{return Ok(None);};if keep{result.as_array_mut().unwrap().push(value.clone());}}else{result.as_array_mut().unwrap().push(next_value);}
   }Some(result)
  },
  Some("iterate")=>{
   let (Some(mut state),Some(maximum))=(child!(&node["initial"])?,child!(&node["maximum"])?.and_then(|v|v.as_i64()))else{return Ok(None);};
   if maximum<0{return Ok(None);}let state_name=node["stateName"].as_str().unwrap_or("state");let index_name=node["indexName"].as_str().unwrap_or("iteration");if state_name==index_name{return Ok(None);}
   let mut round=0i64;let complete=loop{b.spend(1,1)?;let mut local=env.clone();local.insert(state_name.into(),state.clone());local.insert(index_name.into(),json!(round));let Some(condition)=reduce(&node["condition"],input,&local,functions,b,c,next)?.and_then(|v|v.as_bool())else{return Ok(None);};if !condition{break true;}if round==maximum{break false;}let Some(value)=reduce(&node["body"],input,&local,functions,b,c,next)?else{return Ok(None);};state=value;round=round.checked_add(1).ok_or("E_RESOURCE: original static recurrence index overflow")?;};
   Some(json!({"state":state,"iterations":round,"complete":complete}))
  },
  Some("concat")=>{
   let Some(args)=node["args"].as_array()else{return Ok(None);};let mut values=Vec::new();for arg in args{let Some(v)=child!(arg)?else{return Ok(None);};values.push(v);}
   if !values.is_empty()&&values.iter().all(Value::is_array){let result=values.into_iter().flat_map(|v|v.as_array().cloned().unwrap()).collect::<Vec<_>>();Some(json!(result))}
   else if !values.is_empty()&&values.iter().all(|v|v.as_str().is_some_and(str::is_ascii)){Some(json!(values.iter().map(|v|v.as_str().unwrap()).collect::<String>()))}else{None}
  },
  Some("compare")=>{let Some(args)=node["args"].as_array().filter(|a|a.len()==2)else{return Ok(None);};let (Some(a),Some(z))=(child!(&args[0])?,child!(&args[1])?)else{return Ok(None);};
   match node["operator"].as_str(){Some("eq"|"ne")if exact_scalar_comparable(&a,&z)=>Some(json!(if node["operator"]=="eq"{a==z}else{a!=z})),Some("lt"|"le"|"gt"|"ge")=>{let(Some(a),Some(z))=(a.as_i64(),z.as_i64())else{return Ok(None);};Some(json!(match node["operator"].as_str().unwrap(){"lt"=>a<z,"le"=>a<=z,"gt"=>a>z,_=>a>=z}))},_=>None}
  },
  Some("length")=>{let Some(v)=child!(&node["value"])?else{return Ok(None);};if let Some(rows)=v.as_array(){Some(json!(rows.len()))}else if let Some(fields)=v.as_object(){Some(json!(fields.len()))}else if let Some(s)=v.as_str().filter(|s|s.is_ascii()){Some(json!(s.len()))}else{None}},
  Some("at")=>{let (Some(v),Some(key))=(child!(&node["value"])?,child!(&node["key"])?)else{return Ok(None);};if let Some(k)=key.as_str(){v.get(k).cloned()}else if let Some(k)=key.as_u64().and_then(|n|usize::try_from(n).ok()){v.get(k).cloned()}else{None}},
  _=>None
 };
 if let Some(value)=&result{b.memory(value)?;}Ok(result)
}
fn same_represented_value(a:&Value,z:&Value)->Option<bool>{
 // Do not assume native canonical Unicode comparison or float rounding.
 if exact_scalar_comparable(a,z){return Some(a==z);}
 match(a,z){
  (Value::Array(a),Value::Array(z))=>{if a.len()!=z.len(){return Some(false);}let mut same=true;for(a,z)in a.iter().zip(z){same&=same_represented_value(a,z)?;}Some(same)},
  (Value::Object(a),Value::Object(z))=>{if a.keys().ne(z.keys()){return Some(false);}let mut same=true;for(k,v)in a{same&=same_represented_value(v,&z[k])?;}Some(same)},
  _=>None
 }
}
/// Each correction is an exact original-source edit. The static proof
/// excludes candidate behavior and independently authored held labels from
/// the invention process. All edits are reopened against the original source
/// snapshot and combined only when their original intervals do not overlap.
pub(super) fn propose(snapshot:&Value,targets:&[(source_port_inventory::Declaration,Value,Vec<Value>)],requirements:&Value,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(192<<20);
 let assessment=&requirements["actualOriginalStaticDevelopmentAssessmentPlan"]["actualOriginalTypedDevelopmentAssessmentPlans"];
 let mut drafts=Vec::new();let mut unresolved=Vec::new();
 for (d,signature,rules) in targets{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: original static source countermodel synthesis".into());}
  let cases=assessment.as_array().into_iter().flatten().filter(|row|row["actualOriginalTypedDeclaration"]==d.entry).flat_map(|row|row["actualOriginalDerivedDevelopmentCases"].as_array().into_iter().flatten()).collect::<Vec<_>>();
  if cases.is_empty(){continue;}
  let port=match source_port_inventory::link(snapshot,d,grant,b,c){Ok(p)=>p,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")||e.starts_with("E_RESOURCE")=>return Err(e),Err(e)=>{unresolved.push(json!({"originalEntry":d.entry,"actualOriginalSemanticNormalizationUnavailable":e}));continue;}};
  let normalized=match b.investigation_slice(4){Ok(mut child)=>{let actual=whole_project_goal::normalize_original_source(&port.program,&mut child,c);b.settle_investigation(&child)?;match actual{Ok(v)=>v,Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(_)=>None}},Err(_)=>None};
  let mut contradictions=Vec::new();let mut known=Vec::new();
  for case in cases{
   let input=&case["body"]["originalInput"];let expected=&case["body"]["originalExpectedReturn"];
   if !source_projection::matches(&signature["inputProjection"],input)?||!source_projection::matches_value_shape(&signature["returnProjection"]["shape"],expected)?{continue;}
   let Some(actual)=reduce(&port.program["body"],input,&BTreeMap::new(),&port.program["functions"],b,c,0)?else{unresolved.push(json!({"originalEntry":d.entry,"actualOriginalDevelopmentCase":case["id"],"actualStaticOriginalTermReductionUnresolved":true}));continue;};
   if !source_projection::matches_value_shape(&signature["returnProjection"]["shape"],&actual)?{continue;}
   let Some(same)=same_represented_value(&actual,expected)else{continue;};
   let evidence=json!({"actualOriginalDevelopmentCase":case["id"],"actualOriginalInput":input,"actualStaticOriginalSourceResult":actual,"actualOriginalEagerLexicalDataflowRetained":true,"actualOriginalContractExpectedResult":expected,"actualOriginalNormalizedSourceTermDigest":normalized.as_ref().map(|term|digest("control.original-static-reduced-source-term",term)).transpose()?,"actualOriginalSourceNormalizationEstablished":normalized.is_some(),"actualOriginalLinkedSourceProgramDigest":port.program_digest,"actualSourceRuntimeExecuted":false,"actualStaticCountermodel":!same});
   if same{known.push(evidence);}else{contradictions.push(evidence);}
  }
  if contradictions.is_empty(){continue;}
  let Some(mut draft)=repository_semantic_search::static_documentary_body_draft(snapshot,d,signature,rules,memory,c)?else{unresolved.push(json!({"originalEntry":d.entry,"actualOriginalContractCountermodels":contradictions,"actualExactSourceReplacementUnresolved":true}));continue;};
  draft["actualOriginalStaticCountermodels"]=json!(contradictions);draft["actualOriginalStaticallyMatchedContractCases"]=json!(known);draft["actualOriginalLinkedSourceClosure"]=port.actual_source_binding["actualSourceClosure"].clone();drafts.push(draft);
 }
 if drafts.is_empty(){return Ok(None);}
 let (original,_,original_pin)=super::super::super::repository::snapshot_index_identity(snapshot,c)?;
 let mut grouped=BTreeMap::<String,Vec<&Value>>::new();for draft in &drafts{grouped.entry(draft["path"].as_str().ok_or("E_INTEGRITY: original draft path missing")?.to_owned()).or_default().push(draft);}
 let mut next=snapshot.clone();let mut transaction=Vec::new();
 for (path,mut edits) in grouped{
  let original_row=original.get(&path).ok_or("E_INTEGRITY: original countermodel source file missing")?;
  let source=original_row["source"].as_str().ok_or("E_INTEGRITY: original source text missing")?;
  edits.sort_by_key(|r|std::cmp::Reverse(r["actualOriginalStaticSourceBodySpan"][0].as_u64().unwrap_or(0)));
  let mut text=source.to_owned();let mut edge=source.len();let mut previous=None;
  for edit in &edits{
   let a=edit["actualOriginalStaticSourceBodySpan"][0].as_u64().ok_or("E_INTEGRITY: original source start")? as usize;let z=edit["actualOriginalStaticSourceBodySpan"][1].as_u64().ok_or("E_INTEGRITY: original source end")? as usize;
   if previous==Some(a)||z>edge{unresolved.push(json!({"originalSourcePath":path,"actualCompetingStaticSourceBodyReplacements":true}));return Ok(None);}
   if edit["beforeSha256"]!=hash(source)||source.get(a..z)!=edit["actualOriginalSourceBodyBefore"].as_str(){return Err("E_INTEGRITY: original contract countermodel source preimage changed".into());}
   text.replace_range(a..z,edit["actualOriginalSourceBodyReplacement"].as_str().ok_or("E_INTEGRITY: original static replacement bytes")?);edge=a;previous=Some(a);
  }
  let row=next["files"].as_array_mut().ok_or("E_INTEGRITY: original snapshot rows")?.iter_mut().find(|r|r["path"]==path).ok_or("E_INTEGRITY: original source row absent")?;
  row["source"]=json!(text);row["sha256"]=json!(hash(&text));if let Some(o)=row.as_object_mut(){o.remove("syntax");o.remove("ast");}
  transaction.push(json!({"path":path,"beforeSource":source,"beforeSha256":hash(source),"afterSource":text,"afterSha256":hash(&text),"actualOriginalSourceBodyPatches":edits}));
 }
 let frozen=digest("control.original-static-contract-source-countermodel-repair",&json!({"originalSourceSnapshotDigest":original_pin,"exactSourceTransactions":transaction}))?;
 next["revision"]=json!(format!("isolated-original-contract-countermodel:{frozen}"));
 super::super::super::repository::snapshot_index_identity(&next,c)?;
 let result=json!({"schema":"asterion.control.original-static-contract-countermodel-repair/1","state":"native-original-static-contract-source-countermodel-candidate-unverified","candidateSnapshot":next,"sourceProposal":{"sourceEdits":transaction,"candidateDigest":frozen,"written":false},"actualSourceTransaction":{"sourceEdits":transaction},"frozenCandidateDigest":frozen,"actualOriginalSourceSnapshotDigest":original_pin,"actualOriginalStaticCountermodelBodyDrafts":drafts,"actualUnresolvedAdditionalSourceObligations":unresolved,"actualOriginalSourcePreimagesVerified":true,"actualOriginalSourceRuntimeExecuted":false,"actualOriginalDevelopmentCasesIndependentlyAuthored":false,"actualIndependentOriginalBehaviorEstablished":false,"actualHostCompilationEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});
 b.memory(&result)?;Ok(Some(result))
}

/// Produce an isolated complementary return-boundary candidate without
/// linking or executing the original source body. This alternative retains
/// actual original normal-return effects and explicitly distinguishes a
/// conditional source disagreement from an independently observed defect.
pub(super) fn propose_return_boundaries(snapshot:&Value,targets:&[(source_port_inventory::Declaration,Value,Vec<Value>)],requirements:&Value,prior:&Value,objective:&str,grant:&Value,b:&mut Budget,c:&AtomicBool)->Result<Option<Value>,String>{
 let memory=grant["memoryBytes"].as_u64().unwrap_or(192<<20);let assessment=&requirements["actualOriginalStaticDevelopmentAssessmentPlan"]["actualOriginalTypedDevelopmentAssessmentPlans"];let mut drafts=vec![];let mut unresolved=vec![];
 for(d,signature,rules)in targets{if c.load(Ordering::Acquire){return Err("E_CANCELLED: complementary original source return boundary".into());}b.spend(1,1)?;
  if prior["actualOriginalStaticCountermodelBodyDrafts"].as_array().into_iter().flatten().any(|r|r["actualOriginalTypedDeclaration"]==d.entry||r["originalEntry"]==d.entry||r["entry"]==d.entry){continue;}
  let cases=assessment.as_array().into_iter().flatten().filter(|row|row["actualOriginalTypedDeclaration"]==d.entry).flat_map(|row|row["actualOriginalDerivedDevelopmentCases"].as_array().into_iter().flatten().cloned()).collect::<Vec<_>>();
  match repository_semantic_search::static_documentary_return_boundary_draft(snapshot,d,signature,rules,&cases,memory,c){Ok(Some(draft))=>{b.memory(&draft)?;drafts.push(draft);},Ok(None)=>unresolved.push(json!({"actualOriginalTypedDeclaration":d.entry,"actualSourceReturnBoundaryCanNotYetEstablishLexicalAndTypedScope":true})),Err(e)if e.starts_with("E_CANCELLED")||e.starts_with("E_INTEGRITY")=>return Err(e),Err(e)=>unresolved.push(json!({"actualOriginalTypedDeclaration":d.entry,"actualSourceReturnBoundaryConstructionUnresolved":e}))}
 }
 if drafts.is_empty(){return Ok(None);}let (original,_,original_pin)=super::super::super::repository::snapshot_index_identity(snapshot,c)?;let mut grouped=BTreeMap::<String,Vec<&Value>>::new();for row in &drafts{grouped.entry(nonempty(row,"path")?).or_default().push(row);}let mut next=snapshot.clone();let mut transactions=vec![];let mut conflicting=vec![];
 for(path,mut rows)in grouped{let source=original.get(&path).and_then(|row|row["source"].as_str()).ok_or("E_INTEGRITY: original return-boundary source missing")?;rows.sort_by_key(|r|std::cmp::Reverse(r["actualOriginalStaticSourceBodySpan"][0].as_u64().unwrap_or(0)));let mut text=source.to_owned();let mut edge=source.len();let mut accepted=vec![];for row in rows{let a=row["actualOriginalStaticSourceBodySpan"][0].as_u64().ok_or("E_INTEGRITY: original return boundary start")?as usize;let z=row["actualOriginalStaticSourceBodySpan"][1].as_u64().ok_or("E_INTEGRITY: original return boundary end")?as usize;if row["beforeSha256"]!=hash(source)||source.get(a..z)!=row["actualOriginalSourceBodyBefore"].as_str(){return Err("E_INTEGRITY: original return boundary source preimage changed".into());}if z>edge{conflicting.push(json!({"actualOriginalSourcePath":path,"actualConflictingBoundaryDraft":row,"actualAlreadyRetainedOverlappingDrafts":accepted}));break;}text.replace_range(a..z,row["actualOriginalSourceBodyReplacement"].as_str().ok_or("E_INTEGRITY: exact return boundary replacement source")?);edge=a;accepted.push(row);}if !conflicting.is_empty(){break;}let target=next["files"].as_array_mut().ok_or("E_INTEGRITY: original source rows")?.iter_mut().find(|r|r["path"]==path).ok_or("E_INTEGRITY: original return boundary source row missing")?;target["source"]=json!(text);target["sha256"]=json!(hash(&text));if let Some(row)=target.as_object_mut(){row.remove("syntax");row.remove("ast");}transactions.push(json!({"path":path,"beforeSource":source,"beforeSha256":hash(source),"afterSource":text,"afterSha256":hash(&text),"actualOriginalSourceReturnBoundaryDrafts":accepted}));}
 if !conflicting.is_empty(){return Ok(Some(json!({"schema":"asterion.control.original-static-return-boundary-repair/1","state":"native-original-return-boundary-competing-source-transactions-unresolved","originalObjective":objective,"actualOriginalStaticReturnBoundaryDrafts":drafts,"actualConflictingOriginalReturnBoundaryDrafts":conflicting,"actualUnresolvedAdditionalSourceObligations":unresolved,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"externalEffectsAuthorized":false})));}
 let frozen=digest("control.original-static-return-boundary-source-transaction",&json!({"originalObjectiveSha256":hash(objective),"originalSourceSnapshotDigest":original_pin,"exactSourceTransactions":transactions}))?;next["revision"]=json!(format!("isolated-original-return-boundary:{frozen}"));super::super::super::repository::snapshot_index_identity(&next,c)?;let languages=drafts.iter().filter_map(|r|r["actualOriginalTypedDeclaration"]["language"].as_str()).collect::<BTreeSet<_>>();let source_language=if languages.len()==1{languages.first().copied()}else{None};let result=json!({"schema":"asterion.control.original-static-return-boundary-repair/1","state":"native-original-static-return-boundary-source-candidate-unverified","originalObjective":objective,"originalSourceSnapshotDigest":original_pin,"candidateSnapshot":next,"sourceProposal":{"sourceEdits":transactions,"candidateDigest":frozen,"written":false},"actualSourceTransaction":{"sourceEdits":transactions},"frozenCandidateDigest":frozen,"actualOriginalStaticReturnBoundaryDrafts":drafts,"actualUnresolvedAdditionalSourceObligations":unresolved,"targetLanguage":source_language,"actualOriginalLanguagesRequiringSeparateCompilerReview":languages,"actualOriginalSourcePreimagesVerified":true,"actualSourceRuntimeExecuted":false,"actualOriginalStaticCountermodelEstablished":false,"actualConditionalReturnExpressionEvidenceIsNotWholeBehavior":true,"actualIndependentOriginalBehaviorEstablished":false,"actualHostCompilationEstablished":false,"actualOriginalCompilerDiagnosticAlternativeAvailable":true,"actualOriginalCompilerDiagnosticOnlyReviewRequired":true,"actualOriginalIndependentBehaviorReviewRequiredAfterCompilation":true,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false});b.memory(&result)?;Ok(Some(result))
}
