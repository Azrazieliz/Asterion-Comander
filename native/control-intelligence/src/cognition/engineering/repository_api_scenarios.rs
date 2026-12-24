//! Source-derived instance API scenario discovery, separate from the pure
//! Java lowering profile. The original issue supplies the behavior, not an
//! entry point or candidate patch. The verified source index supplies actual
//! constructor and method declarations. This emits an isolated host proposal
//! and requires genuine execution to establish any defect.
use super::{digest,nonempty,repository,repository_investigation};
use serde_json::{json,Value};
use std::{collections::BTreeMap,sync::atomic::{AtomicBool,Ordering}};
#[derive(Clone)]struct Literal{value:String,start:usize,end:usize}
fn literals(text:&str)->Vec<Literal>{let mut result=vec![];let mut iter=text.char_indices().peekable();while let Some((start,ch))=iter.next(){if ch!='"'{continue;}let mut value=String::new();let mut end=None;while let Some((at,ch))=iter.next(){if ch=='"'{end=Some(at+1);break;}if ch=='\\'{if let Some((_,next))=iter.next(){value.push(next);}else{break;}}else{value.push(ch);}}if let Some(end)=end{result.push(Literal{value,start,end});}}result}
fn original_case(text:&str)->Result<Value,String>{
 let quotes=literals(text);let mut input=None;let mut expected=None;let mut mapping=BTreeMap::<String,String>::new();let mut evidence=vec![];let mut last=0;
 for literal in &quotes{let prefix=text[last..literal.start].to_lowercase();last=literal.end;let words=prefix.split_whitespace().map(|w|w.trim_matches(|c:char|!c.is_alphanumeric()&&c!='_')).filter(|w|!w.is_empty()).collect::<Vec<_>>();
  if words.ends_with(&["should","return"])||words.ends_with(&["expected"])||words.ends_with(&["expected","output"])||words.ends_with(&["must","return"]){if expected.replace(literal.value.clone()).is_some(){return Err("E_OBJECTIVE: ambiguous original expected output".into());}evidence.push(json!({"role":"expected","sourceSpan":[literal.start,literal.end],"value":literal.value}));}
  else if words.ends_with(&["mapped","to"])&&words.len()>=3{let key=words[words.len()-3];if key.is_empty()||mapping.insert(key.into(),literal.value.clone()).is_some(){return Err("E_OBJECTIVE: ambiguous original mapping".into());}evidence.push(json!({"role":"mapped-value","key":key,"sourceSpan":[literal.start,literal.end],"value":literal.value}));}
  else if words.ends_with(&["for"])||words.ends_with(&["input"])||words.ends_with(&["input","value"]){if input.replace(literal.value.clone()).is_some(){return Err("E_OBJECTIVE: ambiguous original API input".into());}evidence.push(json!({"role":"input","sourceSpan":[literal.start,literal.end],"value":literal.value}));}
 }
 let (Some(input),Some(expected))=(input,expected)else{return Err("E_OBJECTIVE: actual original input and expected output not established".into());};
 let mut generated=vec![];
 // Derive structurally simpler controls only from the exact externally
 // stated literal relation and mapping. No application-specific operator
 // names or reference answer tables are supplied to this mechanism.
 if let Some(removed)=input.strip_suffix(&expected).filter(|x|!x.is_empty()){
  for (key,value) in &mapping{if let Some(at)=expected.find(key){let leading=&expected[..at];let trailing=&expected[at+key.len()..];
   if !leading.is_empty()&&!trailing.is_empty()&&leading.is_ascii()&&trailing.chars().all(|c|!c.is_alphanumeric()){
    let unit=(1..leading.len()).find(|n|leading.len()%n==0&&leading.as_bytes().chunks(*n).all(|p|p==&leading.as_bytes()[..*n]));
    if let Some(len)=unit{let ordinary=format!("{}{key}{trailing}",&leading[..len]);generated.push(json!({"input":ordinary,"expected":value,"basis":"mapped key with source-derived repeated opening delimiter","independentlyAuthored":false}));generated.push(json!({"input":format!("{removed}{ordinary}"),"expected":ordinary,"basis":"original escape prefix on a structurally simpler expression","independentlyAuthored":false}));}
   }
  }}
 }
 Ok(json!({"schema":"asterion.control.original-api-behavior/1","input":input,"expected":expected,"originalMapping":mapping,"generatedControlCases":generated,"sourceLiteralSpans":evidence,"originalObjectiveSha256":asterion_store::persistence::hash(text.as_bytes()),"expectedBehaviorExternallySupplied":true}))
}
fn type_is(value:&Value,wanted:&str)->bool{value.as_str().is_some_and(|x|x==wanted||x.rsplit('.').next()==Some(wanted))}
pub(super) fn run(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let objective=nonempty(q,"objective")?;let snapshot=&q["snapshot"];let index=&q["index"];repository::validate_completed_index(snapshot,index,cancel)?;
 let case=match original_case(&objective){Ok(v)=>v,Err(e)=>return Ok(json!({"state":"original-api-scenario-unresolved","reason":e,"externalEffectsAuthorized":false}))};
 let impact=repository_investigation::impact(index,&objective,cancel)?;let mut rows=vec![];
 for role in impact["rankedSourceSlice"].as_array().into_iter().flatten(){if cancel.load(Ordering::Acquire){return Err("E_CANCELLED: native API scenario discovery".into());}
  let Some(unit)=index["units"].as_array().into_iter().flatten().find(|u|u["path"]==role["path"])else{continue;};
  let mut constructors=BTreeMap::<String,Vec<&Value>>::new();let mut methods=vec![];
  for symbol in unit["file"]["symbols"].as_array().into_iter().flatten(){let abi=&symbol["javaApiSurface"];if abi["visibility"]!="public"||abi["sourceDeclarationOnly"]!=true{continue;}
   let Some(owner)=abi["owner"].as_str()else{continue;};let Some(params)=abi["parameters"].as_array()else{continue;};
   if abi["constructor"]==true&&params.len()==1&&type_is(&params[0]["erasedType"],"Map")&&!case["originalMapping"].as_object().is_none_or(|m|m.is_empty()){
    constructors.entry(owner.into()).or_default().push(symbol);
   }else if abi["constructor"]==true&&params.is_empty()&&case["originalMapping"].as_object().is_some_and(|m|m.is_empty()){constructors.entry(owner.into()).or_default().push(symbol);}
   else if abi["constructor"]==false&&params.len()==1&&type_is(&params[0]["erasedType"],"String")&&type_is(&abi["returnErasedType"],"String"){methods.push(symbol);}
  }
  for symbol in methods{let abi=&symbol["javaApiSurface"];let owner=abi["owner"].as_str().unwrap_or("");
   let owner_args=if abi["static"]==true&&case["originalMapping"].as_object().is_some_and(|m|m.is_empty()){vec![Value::Null]}else{constructors.get(owner).into_iter().flatten().map(|v|json!(v)).collect::<Vec<_>>()};
   for constructor in owner_args{let constructor_args=if constructor.is_null()||constructor["javaApiSurface"]["parameters"].as_array().is_some_and(Vec::is_empty){json!([])}else{json!([{"kind":"map","entries":case["originalMapping"]}])};
    let body=json!({"owner":owner,"sourcePath":unit["path"],"originalSha256":unit["sourceSha256"],"declaration":symbol["id"],"abi":abi,"constructor":constructor,"constructorArguments":constructor_args,"methodArguments":[{"kind":"string","value":case["input"]}],"expected":case["expected"],"impactPriority":role["priority"],"sourceAnchor":role["anchor"],"originalCase":case});
    rows.push(json!({"candidateId":digest("control.source-api-scenario",&body)?,"scenario":body}));
   }
  }
 }
 rows.sort_by(|a,b|b["scenario"]["impactPriority"].as_u64().cmp(&a["scenario"]["impactPriority"].as_u64()).then_with(||a["candidateId"].as_str().cmp(&b["candidateId"].as_str())));
 Ok(json!({"schema":"asterion.control.repository-api-scenario-frontier/1","state":if rows.is_empty(){"original-api-scenario-unresolved"}else{"original-api-scenarios-proposed"},"originalSnapshotDigest":index["snapshotDigest"],"originalObjective":objective,"sourceOriginalCase":case,"scenarios":rows,"ownerSuppliedEntryPoints":false,"nativeBodyLoweringRequired":false,"hostExecutionRequired":true,"actualDefectEstablished":false,"publicationAuthorized":false,"externalEffectsAuthorized":false}))
}

/// Emit isolated instrumentation for an actually selected source scenario.
/// The snapshot pin and exact native candidate identity must match. A real
/// host execution and original-output parity remain mandatory.
pub(super) fn trace_candidate(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let candidate=&q["candidate"];let scenario=&candidate["scenario"];
 if candidate["candidateId"]!=digest("control.source-api-scenario",scenario)?{return Err("E_EVIDENCE: exact original API scenario changed".into());}
 let path=nonempty(scenario,"sourcePath")?;let owner=nonempty(scenario,"owner")?;
 let files=q["snapshot"]["files"].as_array().ok_or("E_SOURCE: original repository files")?;
 let file=files.iter().find(|f|f["path"]==path).ok_or("E_SOURCE: original candidate unit missing")?;
 let source=file["source"].as_str().ok_or("E_SOURCE: original candidate source")?;
 if scenario["originalSha256"]!=asterion_store::persistence::hash(source.as_bytes()){return Err("E_REVISION: trace candidate original path changed".into());}
 let result=crate::reasoning::source::java_trace::instrument(source,&path,&owner,cancel)?;Ok(result)
}

pub(super) fn trace_repair(q:&Value,cancel:&AtomicBool)->Result<Value,String>{
 let candidate=&q["candidate"];let scenario=&candidate["scenario"];
 if candidate["candidateId"]!=digest("control.source-api-scenario",scenario)?||q["observation"]["candidateId"]!=candidate["candidateId"]{return Err("E_EVIDENCE: candidate observation identity changed".into());}
 let path=nonempty(scenario,"sourcePath")?;
 let file=q["snapshot"]["files"].as_array().into_iter().flatten().find(|f|f["path"]==path).ok_or("E_SOURCE: original candidate unit missing")?;
 let source=file["source"].as_str().ok_or("E_SOURCE: original candidate source")?;
 if scenario["originalSha256"]!=asterion_store::persistence::hash(source.as_bytes()){return Err("E_REVISION: original source changed".into());}
 let rows=q["observation"]["cases"].as_array().ok_or("E_EVIDENCE: original and control case observations")?;
 if !rows.iter().any(|r|r["input"]==scenario["originalCase"]["input"]&&r["expected"]==scenario["expected"]&&r["actual"]!=r["expected"]){return Err("E_EVIDENCE: original issue mismatch absent".into());}
 for case in scenario["originalCase"]["generatedControlCases"].as_array().into_iter().flatten(){
  if !rows.iter().any(|r|r["input"]==case["input"]&&r["expected"]==case["expected"]){return Err("E_EVIDENCE: generated control not observed".into());}
 }
 crate::reasoning::source::java_trace::reentry_candidates(source,&path,&q["observation"],cancel)
}
