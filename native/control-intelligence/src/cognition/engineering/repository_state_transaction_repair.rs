//! Original source-state transition synthesis. A source failure-invariance
//! obligation can recruit a reversible mutation transformation derived from
//! actual control-flow paths and scalar member storage declarations. No
//! application vocabulary, expected behavioral answers or external effects.
//! The source proposal is isolated and requires independent behavior review.
use super::*;
use sha2::{Digest,Sha256};
fn sha(s:&str)->String{format!("{:x}",Sha256::digest(s.as_bytes()))}
fn kind(v:&Value)->&str{v["_type"].as_str().unwrap_or("")}
fn body<'a>(v:&'a Value,key:&str)->&'a[Value]{v[key].as_array().map(Vec::as_slice).unwrap_or(&[])}
fn lines(source:&str)->Vec<usize>{std::iter::once(0).chain(source.match_indices('\n').map(|(i,_)|i+1)).collect()}
fn span(v:&Value,offsets:&[usize],source:&str)->Option<(usize,usize)>{let a=offsets.get(v["lineno"].as_u64()?.checked_sub(1)?as usize)?.checked_add(v["col_offset"].as_u64()?as usize)?;let z=offsets.get(v["end_lineno"].as_u64()?.checked_sub(1)?as usize)?.checked_add(v["end_col_offset"].as_u64()?as usize)?;source.get(a..z)?;Some((a,z))}
fn range(v:&Value)->Option<(usize,usize)>{let a=usize::try_from(v[0].as_u64()?).ok()?;let z=usize::try_from(v[1].as_u64()?).ok()?;(a<=z).then_some((a,z))}
fn walk<'a>(v:&'a Value,depth:usize,f:&mut impl FnMut(&'a Value)){if depth>128{return;}f(v);match v{Value::Array(a)=>for x in a{walk(x,depth+1,f)},Value::Object(o)=>for x in o.values(){walk(x,depth+1,f)},_=>{}}}
fn local_walk<'a>(v:&'a Value,depth:usize,f:&mut impl FnMut(&'a Value)){if depth>128||depth>0&&matches!(kind(v),"FunctionDef"|"AsyncFunctionDef"|"ClassDef"|"Lambda"){return;}f(v);match v{Value::Array(a)=>for x in a{local_walk(x,depth+1,f)},Value::Object(o)=>for x in o.values(){local_walk(x,depth+1,f)},_=>{}}}
fn indent(source:&str,a:usize)->Option<&str>{let start=source.get(..a)?.rfind('\n').map_or(0,|i|i+1);let x=source.get(start..a)?;x.chars().all(|c|matches!(c,' '|'\t')).then_some(x)}
fn operator(v:&Value)->Option<&'static str>{match kind(v){"Add"=>Some("+="),"Sub"=>Some("-="),"Mult"=>Some("*="),"Div"=>Some("/="),"FloorDiv"=>Some("//="),"Mod"=>Some("%="),"Pow"=>Some("**="),"LShift"=>Some("<<="),"RShift"=>Some(">>="),"BitOr"=>Some("|="),"BitXor"=>Some("^="),"BitAnd"=>Some("&="),_=>None}}
fn candidate_invariance(architecture:&Value,original:&str,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let contract=&architecture["originalObligationContract"];let graph=&architecture["originalRequirementIntelligenceGraph"]["body"];
 if contract["originalObjective"]!=original||contract["originalSha256"]!=sha(original)||graph["originalObjectiveSha256"]!=sha(original){return Ok(None);}
 let mut bank=control_language_structure::lexical_knowledge::Bank::new(memory/4);let mut concepts=BTreeSet::new();
 // General state-identity relation seeds expand through acquired original
 // lexical concept identities, not repository-specific operation names.
 for word in ["remain","preserve","retain","stay"]{match bank.original_candidates(word,"v",c){Ok(rows)=>concepts.extend(rows.into_keys()),Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>{}}}
 let scope=&contract["originalStructuralScopeGraph"];let mut hypotheses=vec![];
 for node in graph["originalRequirementNodes"].as_array().into_iter().flatten(){let Some((a,z))=range(&node["predicateSpan"])else{continue;};let Some(predicate)=original.get(a..z)else{continue;};if node["originalPredicate"]!=predicate{continue;}
  let overlap=node["acquiredVerbSenseCandidates"].as_array().into_iter().flatten().filter_map(Value::as_str).filter(|x|concepts.contains(*x)).collect::<Vec<_>>();if overlap.is_empty(){continue;}
  let Some(sentence)=contract["actualOriginalRequestSentenceSegments"].as_array().into_iter().flatten().find(|row|range(&row["byteSpan"]).is_some_and(|(x,y)|x<=a&&z<=y))else{continue;};let Some((lo,hi))=range(&sentence["byteSpan"])else{continue;};let Some(text)=original.get(lo..hi)else{continue;};
  let operators=scope["operatorWitnesses"].as_array().into_iter().flatten().filter(|w|range(&w["originalOperator"]["originalSpan"]).is_some_and(|(x,y)|lo<=x&&y<=hi)).collect::<Vec<_>>();
  let negative=operators.iter().filter(|w|w["candidateOperatorFamilies"].as_array().is_some_and(|v|v.iter().any(|x|x=="negative-polarity"))).collect::<Vec<_>>();let modal=operators.iter().filter(|w|w["candidateOperatorFamilies"].as_array().is_some_and(|v|v.iter().any(|x|x=="modal-or-auxiliary"))).collect::<Vec<_>>();
  let temporal=contract["sourceTokens"].as_array().into_iter().flatten().filter(|t|range(&t["originalSpan"]).is_some_and(|(x,y)|lo<=x&&y<=hi&&original.get(x..y)==t["originalText"].as_str())&&t["originalText"].as_str().is_some_and(|v|matches!(v.to_ascii_lowercase().as_str(),"before"|"previously"|"prior"|"earlier"))).collect::<Vec<_>>();
  if negative.is_empty()||modal.is_empty()||temporal.is_empty()||node["directEntityRoleCandidates"].as_array().is_none_or(|v|v.is_empty()){continue;}
  hypotheses.push(json!({"actualOriginalPredicateSpan":[a,z],"actualOriginalStateIdentitySenseCandidates":overlap,"actualOriginalEntireConditionalSourceSpan":[lo,hi],"actualOriginalEntireConditionalSourceText":text,"actualOriginalNegativeScopeWitnesses":negative,"actualOriginalModalRequirementWitnesses":modal,"actualOriginalPriorStateTemporalWitnesses":temporal,"actualOriginalAffectedEntityRoleCandidates":node["directEntityRoleCandidates"],"actualStateEqualityBetweenPriorStateAndFailureOutcomeHypothesis":true,"actualLogicalRequirementIndependentlyEstablished":false}));
 }
 Ok((!hypotheses.is_empty()).then(||json!({"schema":"asterion.control.original-failure-state-identity-obligation-hypothesis/1","actualSourceGraphIdentity":architecture["originalRequirementIntelligenceGraph"]["digest"],"actualOriginalObjectiveSha256":sha(original),"actualStateIdentityHypotheses":hypotheses,"actualExternalEffectsAuthorized":false})))
}
#[derive(Clone)]struct Patch{a:usize,z:usize,text:String}
fn primitive(v:&Value)->bool{kind(v)=="Name"&&matches!(v["id"].as_str(),Some("int"|"float"|"bool"|"str"|"bytes"|"complex"))}
fn immutable_member_roles(snapshot:&Value,memory:u64,c:&AtomicBool)->Result<BTreeMap<String,Vec<Value>>,String>{
 let mut typed=BTreeMap::<String,Vec<Value>>::new();let mut uncertain=BTreeSet::<(String,String,String)>::new();
 for row in snapshot["files"].as_array().into_iter().flatten(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: original mutable source member acquisition".into());}let Some(path)=row["path"].as_str().filter(|p|p.ends_with(".py"))else{continue;};let Some(source)=row["source"].as_str()else{continue;};if row["sha256"]!=sha(source){return Err("E_INTEGRITY: original member source identity".into());}
  let ast=match super::super::python_syntax::module(source,memory/8){Ok(v)=>v,Err(_)=>continue};let offsets=lines(source);
  walk(&ast,0,&mut |v|{if kind(v)=="ClassDef"{let class=v["name"].as_str().unwrap_or("");for item in body(v,"body"){
   if kind(item)=="AnnAssign"&&kind(&item["target"])=="Name"{if let Some(name)=item["target"]["id"].as_str(){if primitive(&item["annotation"]){typed.entry(name.into()).or_default().push(json!({"actualOriginalClass":class,"actualOriginalSourcePath":path,"actualOriginalSourceSha256":row["sha256"],"actualOriginalMemberDeclarationSpan":span(item,&offsets,source).map(|(a,z)|[a,z]),"actualOriginalImmutableScalarAnnotation":item["annotation"]["id"]}));}else{uncertain.insert((path.into(),class.into(),name.into()));}}}
   else if matches!(kind(item),"FunctionDef"|"AsyncFunctionDef"){if let Some(name)=item["name"].as_str(){uncertain.insert((path.into(),class.into(),name.into()));}}
  }}});

 }
 typed.retain(|name,roles|{roles.retain(|r|!uncertain.contains(&(r["actualOriginalSourcePath"].as_str().unwrap_or("").into(),r["actualOriginalClass"].as_str().unwrap_or("").into(),name.clone())));!roles.is_empty()});Ok(typed)
}
fn transformation(snapshot:&Value,graph:&Value,typed:&BTreeMap<String,Vec<Value>>,memory:u64,c:&AtomicBool)->Result<Option<Value>,String>{
 let path=graph["actualSourcePath"].as_str().ok_or("E_SCOPE: original transaction source path")?;let Some(row)=snapshot["files"].as_array().into_iter().flatten().find(|f|f["path"]==path)else{return Ok(None);};let source=row["source"].as_str().ok_or("E_SCOPE: exact source bytes")?;if row["sha256"]!=sha(source)||graph["actualSourceSha256"]!=row["sha256"]{return Err("E_INTEGRITY: transaction original source bytes".into());}
 let offsets=lines(source);let ast=super::super::python_syntax::module(source,memory/8)?;let declaration=range(&graph["actualDeclarationSpan"]).ok_or("E_SCOPE: exact original function declaration")?;let mut function=None;walk(&ast,0,&mut |v|{if kind(v)=="FunctionDef"&&span(v,&offsets,source)==Some(declaration){function=Some(v);}});let Some(function)=function else{return Ok(None);};
 let mut captures=BTreeMap::<(usize,usize),&Value>::new();let mut returns=BTreeSet::<(usize,usize)>::new();let mut unsupported=false;
 // A compensating transformation cannot establish atomicity for unknown IO,
 // concurrency, nested resource scopes, or escaping mutable containers.
 // Such cases retain a different source-effect acquisition obligation.
 local_walk(function,0,&mut |v|{if matches!(kind(v),"Await"|"Yield"|"YieldFrom"|"With"|"AsyncWith"|"Try"|"TryStar"){unsupported=true;}});if unsupported{return Ok(None);}
 let frontiers=graph["possibleOriginalFailureEffectFrontiers"].as_array().into_iter().flatten().filter(|f|f["actualFailureOutcomeKind"]=="explicit-false-result").collect::<Vec<_>>();if frontiers.is_empty(){return Ok(None);}
 let mutation_spans=frontiers.iter().filter_map(|f|range(&f["actualOriginalMutationSpan"])).collect::<BTreeSet<_>>();let return_spans=frontiers.iter().filter_map(|f|range(&f["actualOriginalFailureSpan"])).collect::<BTreeSet<_>>();if mutation_spans.is_empty()||return_spans.is_empty(){return Ok(None);}
 local_walk(function,0,&mut |v|{if let Some(s)=span(v,&offsets,source){if mutation_spans.contains(&s)&&kind(v)=="AugAssign"{captures.insert(s,v);}if return_spans.contains(&s)&&kind(v)=="Return"&&kind(&v["value"])=="Constant"&&v["value"]["value"]==false{returns.insert(s);}}});if captures.len()!=mutation_spans.len()||returns!=return_spans{return Ok(None);}
 let mut prefix="__asterion_state_tx".to_owned();while source.contains(&prefix){prefix.push('_');}let log=format!("{prefix}_undo");let receiver=format!("{prefix}_receiver");let old=format!("{prefix}_old");let work=format!("{prefix}_value");let field=format!("{prefix}_field");
 let mut patches=vec![];let mut members=BTreeSet::new();let mut witness=vec![];
 for ((a,z),stmt)in captures{if c.load(Ordering::Acquire){return Err("E_CANCELLED: original state-reversal construction".into());}let target=&stmt["target"];if kind(target)!="Attribute"{return Ok(None);}let Some(attr)=target["attr"].as_str()else{return Ok(None);};let Some(declarations)=typed.get(attr)else{return Ok(None);};let Some((x,y))=span(&target["value"],&offsets,source)else{return Ok(None);};let Some((u,v))=span(&stmt["value"],&offsets,source)else{return Ok(None);};let Some(op)=operator(&stmt["op"])else{return Ok(None);};let Some(ind)=indent(source,a)else{return Ok(None);};let original_receiver=&source[x..y];let rhs=&source[u..v];
  // The actual original augmented operator is retained. The receiver,
  // preimage and RHS are evaluated once, and only the source-declared
  // immutable scalar value is retained in the compensating log.
  let text=format!("{receiver} = {original_receiver}\n{ind}{old} = {receiver}.{attr}\n{ind}{log}.append(({receiver}, {attr:?}, {old}))\n{ind}{work} = {old}\n{ind}{work} {op} {rhs}\n{ind}{receiver}.{attr} = {work}");patches.push(Patch{a,z,text});members.insert(attr.to_owned());witness.push(json!({"actualOriginalMutationSpan":[a,z],"actualOriginalReceiverSpan":[x,y],"actualOriginalOperator":op,"actualOriginalRightOperandSpan":[u,v],"actualOriginalImmutableMemberRoleEvidence":declarations,"actualOriginalReceiverRuntimeIdentityStillRequiresIndependentBehavior":true}));
 }
 let statements=body(function,"body");let first=statements.iter().find(|v|!(kind(v)=="Expr"&&kind(&v["value"])=="Constant"&&v["value"]["value"].is_string())).ok_or("E_SCOPE: original executable function body")?;let(a,_)=span(first,&offsets,source).ok_or("E_SCOPE: original transaction initialization location")?;let ind=indent(source,a).ok_or("E_SCOPE: exact original indentation")?;patches.push(Patch{a,z:a,text:format!("{log} = []\n{ind}")});
 for(a,z)in returns{let Some(ind)=indent(source,a)else{return Ok(None);};let unit=if ind.contains('\t'){"\t"}else{"    "};let mut text=format!("for {receiver}, {field}, {old} in {log}[::-1]:\n");for (i,attr)in members.iter().enumerate(){text.push_str(&format!("{ind}{unit}{} {field} == {attr:?}:\n{ind}{unit}{unit}{receiver}.{attr} = {old}\n",if i==0{"if"}else{"elif"}));}text.push_str(ind);text.push_str(&source[a..z]);patches.push(Patch{a,z,text});}
 patches.sort_by(|x,y|y.a.cmp(&x.a).then(y.z.cmp(&x.z)));let mut revised=source.to_owned();let mut last=source.len();let mut patch_receipts=vec![];
 for patch in patches{if patch.z>last||source.get(patch.a..patch.z).is_none(){return Err("E_INTEGRITY: overlapping original transaction patch extents".into());}revised.replace_range(patch.a..patch.z,&patch.text);last=patch.a;patch_receipts.push(json!({"startByte":patch.a,"endByte":patch.z,"before":&source[patch.a..patch.z],"after":patch.text}));}
 if revised==source||super::super::python_syntax::module(&revised,memory/8).is_err(){return Ok(None);}
 let edited=sha(&revised);let proposal=json!({"state":"source-proposed","sourcePath":path,"beforeSha256":sha(source),"afterSha256":edited,"replacementSource":revised,"actualExactOriginalPatches":patch_receipts,"actualOriginalScalarMemberMutationWitnesses":witness,"actualExplicitFailureEffectFrontiers":frontiers,"actualOriginalPublicFunctionHeaderPreserved":true,"actualAllOrNothingExplicitFalseOutcomeTransformation":true,"actualOtherExceptionalOrConcurrentBehaviorNotEstablished":true,"externalEffectsAuthorized":false,"publicationAuthorized":false});
 Ok(Some(proposal))
}
pub(super) fn propose(q:&Value,architecture:&Value,effects:&Value,c:&AtomicBool)->Result<Option<Value>,String>{
 let original=q["probeObjective"].as_str().or_else(||q["objective"].as_str()).ok_or("E_SCOPE: original repository objective")?;let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);
 let Some(requirement)=candidate_invariance(architecture,original,memory,c)?else{return Ok(None);};let snapshot=&q["snapshot"];let typed=immutable_member_roles(snapshot,memory,c)?;let mut candidates=Vec::new();
 for graph in effects["actualFunctionEffectGraphs"].as_array().into_iter().flatten(){if graph["sourceLanguage"]!="python"||graph["actualFailureEffectFrontiersComplete"]!=true||graph["possibleOriginalFailureEffectFrontiers"].as_array().is_none_or(|v|v.is_empty()){continue;}if let Some(proposal)=transformation(snapshot,graph,&typed,memory,c)?{candidates.push((graph["sourceRoleScore"].as_u64().unwrap_or(0),proposal));}}
 candidates.sort_by(|a,b|b.0.cmp(&a.0));if candidates.is_empty(){return Ok(None);}if candidates.len()>1&&candidates[0].0==candidates[1].0{return Ok(Some(json!({"state":"competing-original-state-transaction-source-proposals","actualOriginalFailureStateObligation":requirement,"actualCompetingSourceCandidates":candidates.iter().map(|(_,v)|v).collect::<Vec<_>>(),"objectiveComplete":false,"externalEffectsAuthorized":false,"publicationAuthorized":false})));}
 let(_,proposal)=candidates.remove(0);let path=proposal["sourcePath"].as_str().ok_or("E_SCOPE: original transaction candidate path")?;let mut candidate=snapshot.clone();let files=candidate["files"].as_array_mut().ok_or("E_SCOPE: source snapshot")?;
 let target=files.iter_mut().find(|f|f["path"]==path).ok_or("E_INTEGRITY: original transaction source missing")?;target["source"]=proposal["replacementSource"].clone();target["sha256"]=proposal["afterSha256"].clone();let pin=digest("control.original-state-transaction-source-candidate",&json!([sha(original),snapshot["revision"],proposal["beforeSha256"],proposal["afterSha256"]]))?;candidate["revision"]=json!(format!("native-candidate:{pin}"));
 Ok(Some(json!({"schema":"asterion.control.objective-source-repair/1","state":"native-frozen-original-failure-state-transaction-candidate","originalObjective":original,"candidateSnapshot":candidate,"sourceProposal":proposal,"frozenSourceCandidateDigest":pin,"actualOriginalFailureStateObligation":requirement,"actualOtherOriginalSourceCandidatesNotSelected":candidates.iter().map(|(_,v)|v).collect::<Vec<_>>(),"actualNativeSourceTransformationConstructed":true,"actualOriginalStateInvariantIndependentlyEstablished":false,"actualHostCompilationEstablished":false,"actualIndependentWholeObjectiveFulfillmentEstablished":false,"actualOriginalSnapshotModified":false,"ownerSuppliedEntryPoints":false,"complete":true,"objectiveComplete":false,"externalEffectsAuthorized":false,"publicationAuthorized":false,"productionActivationAuthorized":false})))
}
