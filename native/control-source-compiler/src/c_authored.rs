//! Original C++ caller assertions are evidence, not an oracle manufactured
//! from the function under investigation. No source or preprocessor execution.
use super::*;
type Clauses = Vec<Value>;
type Case = (Value, Clauses, Vec<Value>, BTreeMap<String,String>);

fn split<'a>(ts:&'a [Token],separator:&str)->Option<Vec<&'a [Token]>> {
 let mut stack=vec![]; let mut start=0;let mut parts=vec![];
 for(i,t) in ts.iter().enumerate(){match t.word.as_str(){
  "("=>stack.push(")"),"["=>stack.push("]"),"{"=>stack.push("}"),
  ")"|"]"|"}"=>if stack.pop()?!=t.word{return None},
  w if w==separator&&stack.is_empty()=>{parts.push(&ts[start..i]);start=i+1;},_=>{}
 }if stack.len()>128{return None;}}
 if !stack.is_empty(){return None;} parts.push(&ts[start..]);Some(parts)
}
fn span(ts:&[Token])->Option<Value>{Some(json!([ts.first()?.byte,ts.last()?.end]))}
fn words(v:&[Token],s:&[&str])->bool{v.len()==s.len()&&v.iter().zip(s).all(|(a,b)|a.word==*b)}
fn integer(ts:&[Token])->Option<i64>{
 let (sign,t)=match ts{[t]=>(1,t),[m,t]if m.word=="-"=>(-1,t),_=>return None};
 if !t.word.bytes().all(|b|b.is_ascii_digit())||t.word.len()>1&&t.word.starts_with('0'){return None;}
 let n=t.word.parse::<i64>().ok()?.checked_mul(sign)?; (i32::MIN as i64..=i32::MAX as i64).contains(&n).then_some(n)
}
fn literal(ts:&[Token],depth:u8)->Option<Value>{if depth>64{return None;}
 if ts.first()?.word=="{"&&ts.last()?.word=="}"{
  let inner=&ts[1..ts.len()-1];if inner.is_empty(){return Some(json!([]));}
  return Some(Value::Array(split(inner,",")?.into_iter().map(|p|literal(p,depth+1)).collect::<Option<_>>()?));
 }
 if let [v]=ts{if v.word.starts_with('"'){return Some(json!(cpp_string_literal(&v.word).ok()?));}if matches!(v.word.as_str(),"true"|"false"){return Some(json!(v.word=="true"));}}
 Some(json!(integer(ts)?))
}
fn type_matches_value(t:&Ty,v:&Value)->bool{match t{
 Ty::String(_)=>v.is_string(),Ty::Bool=>v.is_boolean(),Ty::I32=>v.as_i64().is_some_and(|n|i32::try_from(n).is_ok()),
 Ty::U32=>v.as_u64().is_some_and(|n|u32::try_from(n).is_ok()),Ty::Size=>v.is_u64(),
 Ty::Vector(inner,_)=>v.as_array().is_some_and(|a|a.iter().all(|v|type_matches_value(inner,v))),_=>false,
}}
fn source_directives(sources:&BTreeMap<String,&str>,caller:&str,src:&str,header:&str)->Option<String>{
 let mut bytes=src.as_bytes().to_vec();let mut offset=0;let mut target_seen=false;let mut assert_seen=false;let mut code=false;
 for line in src.split_inclusive('\n'){let t=line.trim();
  // Phase 2 C++ continuation and conditional/redefined assertion mechanisms
  // are not executable evidence under this profile. Comments containing
  // directives are conservatively not accepted.
  if t.ends_with('\\')||t.contains("/*")||t.contains("*/"){return None;}
  if let Some(rest)=t.strip_prefix('#'){if code{return None;}let rest=rest.trim_start().strip_prefix("include")?.trim();
   if rest=="<cassert>"||rest=="<assert.h>"{assert_seen=true;}
   else if rest.starts_with('"')&&rest.ends_with('"'){
    if !original_header_reference(sources,caller,t,header){return None;}target_seen=true;
   } else if !matches!(rest,"<iostream>"|"<vector>"|"<string>"|"<utility>"|"<cstdint>"|"<cstddef>"){return None;}
   for b in &mut bytes[offset..offset+line.len()]{if *b!=b'\n'{*b=b' ';}}
  }else if !t.is_empty()&&!t.starts_with("//"){code=true;}offset+=line.len();
 }(target_seen&&assert_seen).then(||String::from_utf8(bytes).unwrap())
}
fn flat_input(v:&[Token],t:&Ty)->Option<Value>{let d=literal(v,0)?;type_matches_value(t,&d).then_some(d)}
fn field_clause(ts:&[Token],locals:&BTreeMap<String,String>)->Option<Value>{
 let (lhs,rhs)={let p=split(ts,"==")?;if p.len()!=2{return None;}(p[0],p[1])};
 let [first,rest @ ..]=lhs else{return None};let remote=locals.get(&first.word)?;
 let mut path=vec![];for pair in rest.chunks(2){if pair.len()!=2||pair[0].word!="."||!pair[1].identifier{return None;}path.push(&pair[1].word);}if path.is_empty(){return None;}
 let expected=literal(rhs,0)?;if expected.is_array(){return None;}
 Some(json!({"origin":"output-reference-after-call","parameter":remote,"fields":path,"value":expected}))
}
fn matched_call<'a>(ts:&'a [Token],f:&Function,symbol:&str,callback:&Value,path:&str,source_sha:&str,locals:&BTreeMap<String,String>)->Option<(Value,Value,BTreeMap<String,String>)>{
 let neg=usize::from(ts.first()?.word=="!");if ts.get(neg)?.word!=symbol||ts.get(neg+1)?.word!="("{return None;}
 let(args,end)=invocation_arguments(ts,neg+1)?; if args.len()!=f.params.len(){return None;}
 let return_expected=if end+1==ts.len()&&f.result==Ty::Bool{json!(neg==0)}else if neg==0&&ts.get(end+1)?.word=="=="{flat_input(&ts[end+2..],&f.result)?}else{return None;};
 let mut input=serde_json::Map::new();let mut slots=BTreeMap::new();
 for ((name,ty),arg) in f.params.iter().zip(&args){match ty{
  Ty::OutputNamed(original)=>{let [a]=arg.as_slice()else{return None};if locals.get(&a.word)?!=original{return None;}if slots.insert(a.word.clone(),name.clone()).is_some(){return None;}},
  Ty::Named(generic) if f.template.as_ref()==Some(generic)=>{
   let exact=callback.as_array()?.iter().any(|w|w["originalCallableParameter"]==*name&&w["sourcePath"]==path&&w["sourceSha256"]==source_sha&&w["invocationStartByte"]==ts[neg].byte&&w["invocationEndByte"]==ts[end].end&&w["startByte"].as_u64()==arg.first().map(|t|t.byte as u64)&&w["endByte"].as_u64()==arg.last().map(|t|t.end as u64));
   if !exact{return None;}
  },_=>{input.insert(name.clone(),flat_input(arg,ty)?);}
 }}
 Some((Value::Object(input),json!({"origin":"return","value":return_expected}),slots))
}
fn inspect(sources:&BTreeMap<String,&str>,caller:&str,source:&str,header:&str,symbol:&str,f:&Function,callbacks:&Value,c:&AtomicBool)->R<Option<(Vec<Case>,Vec<Value>)>>{
 let Some(clean)=source_directives(sources,caller,source,header)else{return Ok(None)};
 let ts=match lex(&clean,"cpp",c){Ok(t)=>t,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return Ok(None)};
 if ts.len()<6||!words(&ts[..5],&["int","main","(",")","{"])||ts.last().unwrap().word!="}"{return Ok(None);}
 let Some(stmts)=split(&ts[5..ts.len()-1],";")else{return Ok(None)};
 let source_sha=sha(source);let mut locals=BTreeMap::new();let mut cases:Vec<Case>=vec![];let mut unresolved=vec![];let mut pending=None;let mut reserved=BTreeSet::from(["main","assert",symbol]);
 for row in stmts{
  if c.load(Ordering::Acquire){return Err("E_CANCELLED: authored C++ assertion inspection".into());}if row.is_empty(){continue;}
  if row.len()==2&&row[0].identifier&&row[1].identifier&&f.params.iter().any(|(_,t)|matches!(t,Ty::OutputNamed(n)if *n==row[0].word)){
   if !reserved.insert(row[1].word.as_str()){return Ok(None);}locals.insert(row[1].word.clone(),row[0].word.clone());pending=None;continue;
  }
  if row.len()>4&&row[0].word=="auto"&&row[1].identifier&&row[2].word=="="{
   if !reserved.insert(row[1].word.as_str()){return Ok(None);}let mut parser=Parser{tokens:row[3..].to_vec(),at:0,depth:0,cpp:true};
   if parser.inline_lambda().is_err(){return Ok(None);}pending=None;continue;
  }
  if row.len()>3&&words(&row[..3],&["std","::","cout"]){
   if row[3..].chunks(2).any(|p|p.len()!=2||p[0].word!="<<"||!p[1].word.starts_with('"')){return Ok(None);}pending=None;continue;
  }
  if words(row,&["return","0"]){pending=None;break;}
  if row.len()<4||row[0].word!="assert"||row[1].word!="("||row.last().unwrap().word!=")"{return Ok(None);}
  let Some(exprs)=split(&row[2..row.len()-1],"&&")else{return Ok(None)};
  if let Some((input,clause,slots))=matched_call(exprs[0],f,symbol,callbacks,caller,&source_sha,&locals){
   let mut clauses=vec![clause];if let Some(extra)=exprs.iter().skip(1).map(|p|field_clause(p,&slots)).collect::<Option<Vec<_>>>(){clauses.extend(extra);}else{unresolved.push(json!({"span":span(row),"reason":"unmodeled-conjunct-in-original-call-assertion"}));pending=None;continue;}
   cases.push((input,clauses,vec![span(row).unwrap()],slots));pending=Some(cases.len()-1);
  } else if exprs[0].iter().any(|t|t.identifier&&t.word==symbol){
   unresolved.push(json!({"span":span(row),"reason":"target-call-not-qualified-by-this-exact-specialization-and-literal-profile"}));pending=None;
  } else if let Some(i)=pending{let case:&mut Case=&mut cases[i];if let Some(extra)=exprs.iter().map(|e|field_clause(e,&case.3)).collect::<Option<Vec<_>>>(){case.1.extend(extra);case.2.push(span(row).unwrap());}else{pending=None;}}
 }Ok(Some((cases,unresolved)))
}
fn clause_types(unit:&Unit,f:&Function,clauses:&[Value])->bool{
 for clause in clauses {if clause["origin"]=="return"{if !type_matches_value(&f.result,&clause["value"]){return false;}continue;}
  let Some(parameter)=clause["parameter"].as_str()else{return false;};
  let Some((_,Ty::OutputNamed(record)))=f.params.iter().find(|(n,_)|n==parameter)else{return false;};
  let mut ty=Ty::Named(record.clone());let Some(fields)=clause["fields"].as_array()else{return false;};
  for field in fields{let Ty::Named(ref record)=ty else{return false;};let Some((_,member))=unit.types.get(record).and_then(|fs|fs.iter().find(|(n,_)|Some(n.as_str())==field.as_str()))else{return false;};ty=member.clone();}
  if !type_matches_value(&ty,&clause["value"]){return false;}
 }true
}
fn original_conjunction(clauses:&[Value],wrapped:bool)->Value{
 let requirements=clauses.iter().map(|clause|if clause["origin"]=="return"{
  json!({"path":if wrapped{vec!["return"]}else{vec![]},"requires":[],"equals":clause["value"]})
 }else{
  let mut path=vec![json!("outputs"),clause["parameter"].clone(),json!("value")];path.extend(clause["fields"].as_array().into_iter().flatten().cloned());
  json!({"path":path,"requires":[{"path":["outputs",clause["parameter"],"written"],"equals":true}],"equals":clause["value"]})
 }).collect::<Vec<_>>();json!({"schema":"asterion.control.source-observation-conjunction/1","requirements":requirements})
}
/// Source-authored constraints, never complete invented expected objects.
pub fn discover_authored(host:&dyn HostSemantics,snapshot:&Value,entry:&Value,binding:&Value,memory:u64,c:&AtomicBool)->R<(Vec<Value>,Value)>{
 let header=nonempty(entry,"path")?;let symbol=nonempty(entry,"symbol")?;
 if host.resident_bytes(snapshot)?.saturating_mul(2)>memory{return Err("E_RESOURCE: original source assertion snapshot admission".into());}
 let mut sources=BTreeMap::new();for row in snapshot["files"].as_array().into_iter().flatten(){let p=nonempty(row,"path")?;let v=row["source"].as_str().ok_or("E_SOURCE: missing original source")?;if sources.insert(p,v).is_some(){return Err("E_SOURCE: duplicate original source path".into());}}
 let empty=||Ok((vec![],json!({"state":"cpp-original-assertions-unavailable"})));
 let Some(src)=sources.get(&header)else{return empty();};if !header.ends_with(".h")&&!header.ends_with(".hpp"){return empty();}
 if (src.len()as u64).saturating_mul(128)>memory{return Err("E_RESOURCE: source header assertion admission".into());}
 let unit=match c_module(&header,src,true,c){Ok(u)=>u,Err(e)if e.starts_with("E_CANCELLED")=>return Err(e),Err(_)=>return empty()};
 let Some(f)=unit.functions.get(&symbol)else{return empty()};if binding["sourceSha256"]!=sha(src)||binding["entry"]!=symbol{return Err("E_EVIDENCE: original binding and authored C++ target differ".into());}
 let mut cases=vec![];let mut considered=0;let mut admitted=0;let mut retained=0u64;let mut unsupported=vec![];
 for(path,source)in &sources{
  if !matches!(path.rsplit('.').next(),Some("cpp"|"cc"|"cxx"))||!(path.split('/').any(|p|matches!(p,"tests"|"test"))||path.ends_with("_test.cpp")){continue;}
  if (source.len()as u64).saturating_mul(128)>memory{return Err("E_RESOURCE: original C++ test source admission".into());}considered+=1;
  let Some((discovered,unresolved))=inspect(&sources,path,source,&header,&symbol,f,&binding["originalInlineCallbackSpecializations"],c)?else{continue};admitted+=1;let caller_sha=sha(source);let target_sha=sha(src);
  for row in unresolved{let detail=json!({"sourcePath":path,"sourceSha256":caller_sha,"observation":row});retained=retained.saturating_add(host.resident_bytes(&detail)?.saturating_mul(4));if retained>memory/2{return Err("E_RESOURCE: original authored C++ unqualified observations".into());}unsupported.push(detail);}
  for(input,clauses,spans,_)in discovered{if !clause_types(&unit,f,&clauses){continue;}let evidence=json!({"sourcePath":path,"sourceSha256":caller_sha,"testSymbol":"main","assertionByteSpans":spans,"targetPath":header,"targetSymbol":symbol,"targetSourceSha256":target_sha,"input":input,"expected":{"kind":"cpp-original-observation-clauses","originalOutputProjectionWrapped":f.params.iter().any(|(_,ty)|matches!(ty,Ty::OutputNamed(_))),"conjunction":original_conjunction(&clauses,f.params.iter().any(|(_,ty)|matches!(ty,Ty::OutputNamed(_)))),"clauses":clauses},"originalRepositoryAuthoredEvidence":true,"independentOfCurrentNativeObjectiveGeneration":true,"actualOriginalHostTestExecutedByNativeInference":false,"authorIdentityVerified":false});let row=json!({"id":host.digest("control.source.repository.authored-evidence",&evidence)?,"evidence":evidence});retained=retained.saturating_add(host.resident_bytes(&row)?.saturating_mul(4));if retained>memory/2{return Err("E_RESOURCE: original authored C++ constraints admission".into());}cases.push(row);}
 }let count=cases.len();Ok((cases,json!({"state":"original-cpp-caller-observations-extracted","sourceTestFilesConsidered":considered,"admittedMainBodies":admitted,"qualifiedAssertionCases":count,"unqualifiedOriginalTargetCallAssertions":unsupported,"actualOriginalHostTestExecuted":false})))
}
/// A predicate may inspect an output field only when that original output
/// reference is known to have been written. Otherwise the caller's prior
/// object is not known and must not be manufactured as a contradiction.
pub fn assess_authored_cpp(expected:&Value,output:&Value)->Option<bool>{
 crate::observation_constraints::assess(&expected["conjunction"],output)
}
pub fn cpp_constraints_conflict(a:&Value,b:&Value)->Option<bool>{
 crate::observation_constraints::conflicts(&a["conjunction"],&b["conjunction"])
}
