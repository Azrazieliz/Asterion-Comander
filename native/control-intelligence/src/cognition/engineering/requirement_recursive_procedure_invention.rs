//! Construct original typed recursive procedures or acquire an exact named
//! owned recursive mechanism, then independently invent an explicit native
//! continuation/control-stack execution architecture. The original source
//! semantics, continuation lowering and external qualification remain
//! distinct. No prewritten graph or recurrence-family generator supplies
//! the algorithm.
use super::*;
use super::requirement_quantified_query_invention as language;
use super::super::recursive_continuation_compiler as continuity;
type R<T>=Result<T,String>;
type Fields=BTreeMap<String,Value>;
fn name(s:&str)->bool{s.chars().next().is_some_and(|c|c.is_alphabetic()||c=='_')&&s.chars().all(|c|c.is_alphanumeric()||c=='_')}
fn sections(text:&str)->R<Vec<(usize,usize)>>{
 let mut rows=vec![];let mut start=0;let mut quoted=false;let mut escape=false;let mut depth=0i32;
 for(i,ch)in text.char_indices(){
  if quoted{if escape{escape=false}else if ch=='\\'{escape=true}else if ch=='"'{quoted=false}continue;}
  match ch{'"'=>quoted=true,'('| '['=>depth+=1,')'|']'=>depth-=1,';' if depth==0=>{if !text[start..i].trim().is_empty(){rows.push((start,i));}start=i+1;},_=>{}}
  if depth<0{return Err("Unbalanced original recursive requirement".into());}
 }
 if depth!=0||quoted{return Err("Incomplete original recursive requirement".into());}
 if !text[start..].trim().is_empty(){rows.push((start,text.len()));}Ok(rows)
}
fn record(fields:Fields)->Value{json!({"kind":"record","fields":fields,"additional":false})}
fn fields(t:&Value)->R<Fields>{Ok(t["fields"].as_object().ok_or("Original recursive source has no actual named input roles")?.iter().map(|(k,v)|(k.clone(),v.clone())).collect())}
fn input_to_formal(x:&mut Value,formals:&Fields)->R<()>{
 if x["op"]=="const"{return Ok(());}
 if x["op"]=="input"{if let Some(path)=x["path"].as_str(){for key in formals.keys(){if path==format!("/{}",esc(key)){*x=json!({"op":"var","name":key});return Ok(());}}}return Ok(());}
 match x{Value::Object(o)=>for(k,v)in o{if k!="pattern"{input_to_formal(v,formals)?;}},Value::Array(a)=>for v in a{input_to_formal(v,formals)?;},_=>{}}Ok(())
}
struct Original{program:Value,input:Value,output:Value,evidence:Value}
fn natural(objective:&str,catalog:&[Owned])->R<Original>{
 let mut declarations=String::new();let mut definitions=BTreeMap::<String,(language::LocalSignature,String,(usize,usize))>::new();let mut result=None;
 for(a,z)in sections(objective)?{let raw=objective[a..z].trim();let(first,rest)=raw.split_once(char::is_whitespace).ok_or("Original recursive section lacks its connective")?;
  match first.to_ascii_lowercase().as_str(){
   "input"|"inputs"|"given"=>{if !definitions.is_empty()||result.is_some(){return Err("Original recursive inputs must precede procedure definitions".into());}declarations.push_str(raw);declarations.push(';');},
   "define"|"derive"=>{if result.is_some(){return Err("Unexpected procedure definition after requested result".into());}let(signature,body)=rest.split_once('=').ok_or("Original recursive function has no defining expression")?;let (n,arguments,output)=language::formal_signature(signature.trim(),catalog)?;
    let physical=format!("native_derived_{}",&hash(&format!("{objective}:{n}"))[..16]);let signature=language::LocalSignature{symbol:physical,arguments,result:output};
    if definitions.insert(n,(signature,body.trim().into(),(a,z))).is_some(){return Err("Competing original recursive function identities".into());}
   },
   "return"|"output"=>{if result.replace(rest.trim().to_owned()).is_some(){return Err("Competing original recursive result interfaces".into());}},
   _=>return Err(format!("Unresolved original recursive requirement connective {first}"))
  }
 }
 if definitions.is_empty(){return Err("No original typed recursive procedure declarations".into());}
 let source_types=language::schema(&declarations,catalog)?;let local=definitions.iter().map(|(n,(s,_,_))|(n.clone(),s.clone())).collect::<BTreeMap<_,_>>();
 let mut functions=BTreeMap::new();let mut global=Fields::new();let mut evidence=vec![];
 for(n,(signature,body,span))in &definitions{
  let mut known=source_types.clone();known.extend(signature.arguments.clone());
  let mut fragment=language::recursive_fragment(body,catalog,&known,&local,&signature.symbol)?;
  if !control_source_compiler::value_projection::implies(&fragment.output,&signature.result).unwrap_or(false){return Err(format!("Original recursive result type not established for {n}"));}
  for(k,t)in &fragment.inputs{if !signature.arguments.contains_key(k){global.insert(k.clone(),t.clone());}}
  input_to_formal(&mut fragment.body,&signature.arguments)?;
  for(k,v)in fragment.functions{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: independently acquired recursive source symbol collision".into());}}
  let parameters=signature.arguments.keys().cloned().collect::<Vec<_>>();
  if functions.insert(signature.symbol.clone(),json!({"parameters":parameters,"body":fragment.body})).is_some(){return Err("E_INTEGRITY: original inferred procedure symbol collision".into());}
  evidence.push(json!({"actualOriginalProcedureName":n,"actualOriginalRequirementSpan":span,"actualDerivedNativeSymbol":signature.symbol,"actualFormalRoleTypes":signature.arguments,"actualReturnType":signature.result,"actualOriginalExpressionMeaning":fragment.description,"actualAcquiredSourceMechanisms":fragment.source_rows}));
 }
 let result=result.ok_or("Original recursive project has no returned expression")?;
 let fragment=language::recursive_fragment(&result,catalog,&source_types,&local,"recursive_original_result")?;
 global.extend(fragment.inputs.clone());for(k,v)in fragment.functions{if functions.insert(k,v).is_some(){return Err("E_INTEGRITY: original result acquired source symbol collision".into());}}
 let p=program(fragment.body,&functions);analysis::pure_closed(&p)?;
 if !continuity::contains_recursion(&p){return Err("No reachable recursive original behavior derived from the typed requirements".into());}
 // Unreferenced original definitions would not have been accomplished.
 fn calls(v:&Value,out:&mut BTreeSet<String>){match v{Value::Object(o)=>{if v["op"]=="const"{return;}if v["op"]=="call"{if let Some(n)=v["name"].as_str(){out.insert(n.into());}}for x in o.values(){calls(x,out);}},Value::Array(a)=>for x in a{calls(x,out);},_=>{}}}
 let mut found=BTreeSet::new();let mut reached=BTreeSet::new();calls(&p["body"],&mut found);while let Some(n)=found.pop_first(){if reached.insert(n.clone()){calls(&p["functions"][&n]["body"],&mut found);}}
 if local.values().any(|s|!reached.contains(&s.symbol)){return Err("At least one original declared recursive procedure is disconnected from the requested result".into());}
 Ok(Original{program:p,input:record(global),output:fragment.output,evidence:json!({"actualOriginalTypedProcedureDefinitions":evidence,"actualOriginalReturnExpression":fragment.description,"actualOriginalResultAcquiredSourceMechanisms":fragment.source_rows,"actualNativeOriginalProcedureSourceDerivedWithoutExistingRecurrenceFixture":true})})
}
fn acquired(objective:&str,catalog:&[Owned])->R<Original>{
 let terms=words(objective);let choices=catalog.iter().filter(|o|continuity::contains_recursion(&o.port.program)&&analysis::pure_closed(&o.port.program).is_ok()).filter(|o|{
  let symbol=o.port.declaration.entry["symbol"].as_str().unwrap_or("");let need=words(symbol);!need.is_empty()&&need.is_subset(&terms)
 }).collect::<Vec<_>>();
 let [role]=choices.as_slice()else{return Err("No unique actual recursively executable owned source role is named by the original objective".into());};
 let input=role.port.signature["inputProjection"]["shape"].clone();let output=role.port.signature["returnProjection"]["shape"].clone();let _=fields(&input)?;
 Ok(Original{program:role.port.program.clone(),input,output,evidence:json!({"actualOriginalAcquiredRecursiveSourceRole":owned_row(role),"actualOriginalRecurrenceAlreadyExistedInOwnedSource":true,"actualOriginalSourceOptimizationOrCompositionRequested":true})})
}
pub(super) fn requested(s:&str)->bool{let s=s.to_ascii_lowercase();s.contains("recursiv")||s.contains("recursion")||s.contains("define ")&&s.contains("if ")&&(s.contains(" returns ")||s.contains("->"))}
pub(super) fn run(q:&Value,objective:&str,root:&str,graph:&Value,catalog:&[Owned],b:&mut Budget,c:&AtomicBool)->R<Option<Value>>{
 if !requested(objective)||graph["body"]["originalObjectiveSha256"]!=hash(objective)||graph["digest"]!=hash(&graph["body"].to_string()){return Ok(None);}
 let host=super::application_computation_project::split(objective);
 let mut original=match if host.core.contains(';')&&host.core.to_ascii_lowercase().contains("define "){natural(&host.core,catalog)}else{acquired(&host.core,catalog)}{Ok(x)=>x,Err(reason)=>return Ok(Some(json!({"state":"native-original-recursive-procedure-meaning-unresolved","actualOriginalRecursiveProcedureBlocker":reason,"originalObjective":objective,"externalEffectsAuthorized":false})))};
 for row in original.evidence["actualOriginalTypedProcedureDefinitions"].as_array_mut().into_iter().flatten(){if let (Some(a),Some(z))=(row["actualOriginalRequirementSpan"][0].as_u64(),row["actualOriginalRequirementSpan"][1].as_u64()){row["actualOriginalRequirementSpan"]=json!(host.span((a as usize,z as usize)));}}
 let maximum=q["grant"]["maxRecursiveContinuationTransitions"].as_u64().unwrap_or(65536);
 let(candidate,architecture)=continuity::compile(&original.program,maximum,c)?;
 b.memory(&json!({"original":original.program,"candidate":candidate,"architecture":architecture}))?;
 let mut rows=vec![];let mut distinct=BTreeSet::new();for seed in 0..8{
  let Some(data)=boundary_value(&original.input,seed,0)else{continue;};if !distinct.insert(data.to_string()){continue;}
  let expected=match b.run(&original.program,&data,c){Ok(x)=>x,Err(e)if e.starts_with("E_TYPE")||e.starts_with("E_EXECUTION")||e.starts_with("E_RESOURCE")=>continue,Err(e)=>return Err(e)};
  let actual=b.run(&candidate,&data,c)?;
  if actual["output"]!=expected["output"]{return Err("E_INTEGRITY: explicit original recursion continuation changed successful original procedure semantics".into());}
  rows.push(json!({"input":data,"actualSeparateOriginalProcedureOutput":expected["output"],"actualExplicitNativeContinuationOutput":actual["output"],"actualOriginalReceipt":expected["receipt"],"actualContinuationReceipt":actual["receipt"],"matched":true,"independentlyAuthoredWholeObjective":false}));
 }
 let(mut files,language,complete)=super::super::repository_system_invention::package_inferred_source_workflow(&candidate,None,&original.input,&original.output,objective,&[],None)?;
 let application=super::application_computation_project::integrate(&host,objective,&mut files,&language,&original.input,&original.output,&candidate,&original.evidence["actualOriginalTypedProcedureDefinitions"])?;
 Ok(Some(json!({"schema":"asterion.control.recursive-original-procedure-invention/1","state":if files.is_empty(){"native-original-recursive-procedure-lowering-unresolved"}else{"native-original-recursive-procedure-source-candidate-unqualified"},"originalObjective":objective,"sourceRoot":root,"originalRequirementGraphDigest":graph["digest"],"actualOriginalDerivedOrAcquiredProcedureSemantics":original.evidence,"actualOriginalProcedureProgramDigest":digest("control.target-source-program",&original.program)?,"actualOriginalRecursiveContinuationArchitecture":architecture,"actualSeparateNativeExpressionReplay":rows,"actualInternalLoweringWitnessCount":rows.len(),"actualNativeRecursiveProcedureSemanticsEstablished":rows.len()>=2,"derivedPublicInputInterface":original.input,"derivedPublicOutputInterface":original.output,"program":candidate,"frozenProgramDigest":digest("control.target-source-program",&candidate)?,"generatedFiles":files,"actualSourceComputationApplication":application,"targetLanguageSelection":language,"actualTargetBackendPackageGenerated":complete,"completeTargetSourcePackage":false,"actualHostCompilationEstablished":false,"originalIndependentMeaningEstablished":false,"actualWholeOriginalObjectiveFulfillmentEstablished":false,"productionActivationAuthorized":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"receipt":b.receipt()})))
}
