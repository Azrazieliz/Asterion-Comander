//! Learn an executable, guarded expression-revision operator from exact
//! source changes and independently observed *actual* before/after behavior.
//! The operator maps a neutral typed IR expression to a proposed expression;
//! it does not compile, install, edit a repository or authorize execution.
//! All construction and independent destination qualification continue to use
//! the shared native goal/acquired-source grammar.
use super::{esc,sha,stop,R};
use serde_json::{json,Value};
use std::collections::{BTreeMap,BTreeSet};
use std::sync::atomic::AtomicBool;

fn expr(v:&Value)->bool{v["op"].as_str().is_some()}
fn lit(v:Value)->Value{json!({"op":"const","value":v})}
fn subject(path:&str)->Value{if path.is_empty(){json!({"op":"var","name":"subject"})}else{json!({"op":"get","value":{"op":"var","name":"subject"},"path":path})}}
fn eq(a:Value,b:Value)->Value{json!({"op":"compare","operator":"eq","args":[a,b]})}
fn child(p:&str,k:&str)->String{format!("{p}/{}",esc(k))}
fn actual_path(p:&str)->bool{!p.is_empty()&&!p.starts_with('/')&&!p.contains('\\')&&p.split('/').all(|x|!x.is_empty()&&x!="."&&x!="..")}
fn pin(v:&Value)->Option<&str>{v.as_str().filter(|x|x.len()==64&&x.bytes().all(|b|b.is_ascii_hexdigit()))}
fn expression_paths<'a>(v:&'a Value,p:&str,out:&mut Vec<(String,&'a Value)>,depth:u8){
 if depth>20||out.len()>512{return;}if expr(v){out.push((p.to_owned(),v));if v["op"]=="const"{return;}}
 match v{Value::Object(o)=>for(k,x)in o{if v["op"]!="match"||k!="pattern"{expression_paths(x,&child(p,k),out,depth+1)}},Value::Array(a)=>for(i,x)in a.iter().enumerate(){expression_paths(x,&format!("{p}/{i}"),out,depth+1)},_=>{}}
}
/// Descend only through a unique changed child. The smallest containing
/// original expression is the reusable repair site; sibling changes are
/// kept together rather than attributed to unrelated atomic edits.
fn site(a:&Value,b:&Value,p:&str,depth:u8)->Option<String>{
 if depth>32||a==b{return None;}
 let mut nested=None;
 match(a,b){
  (Value::Object(x),Value::Object(y)) if x.keys().eq(y.keys())=>{let changed=x.iter().filter(|(k,v)|y.get(*k)!=Some(*v)).collect::<Vec<_>>();if let [(k,v)]=changed.as_slice(){nested=site(v,&y[*k],&child(p,k),depth+1);}},
  (Value::Array(x),Value::Array(y)) if x.len()==y.len()=>{let changed=x.iter().zip(y).enumerate().filter(|(_, (a,b))|a!=b).collect::<Vec<_>>();if let [(i,(a,b))]=changed.as_slice(){nested=site(a,b,&format!("{p}/{i}"),depth+1);}},
  _=>{}
 }
 nested.or_else(||(expr(a)&&expr(b)).then(||p.to_owned()))
}
/// Build a new syntax expression from real source structure and movable
/// operand identities. Unchanged expressions become holes carrying the actual
/// destination operand; uniquely relocated expressions become dataflow
/// edges. Historical source values/names are not replayed as operand data.
fn construct(after:&Value,before:&Value,p:&str,paths:&[(String,&Value)],copied:&mut BTreeSet<String>,depth:u8)->Option<Value>{
 if depth>32{return None;}
 if expr(after){
  if before.pointer(p)==Some(after){copied.insert(p.to_owned());return Some(subject(p));}
  let matching=paths.iter().filter(|(_,v)|*v==after).collect::<Vec<_>>();
  if let [(origin,_)]=matching.as_slice(){copied.insert(origin.clone());return Some(subject(origin));}
  if matching.len()>1||after["op"]=="const"{return None;}
 }
 match after{
  Value::Object(o)=>{
   // Match patterns can carry arbitrary literal data or bindings. Do not
   // turn an old pattern value into an automatically transferred repair.
   if after["op"]=="match"&&before.pointer(p)!=Some(after){return None;}
   let fields=o.iter().map(|(k,v)|Some((k.clone(),construct(v,before,&child(p,k),paths,copied,depth+1)?))).collect::<Option<BTreeMap<_,_>>>()?;
   Some(json!({"op":"record","fields":fields}))
  },
  Value::Array(a)=>Some(json!({"op":"array","items":a.iter().enumerate().map(|(i,v)|construct(v,before,&format!("{p}/{i}"),paths,copied,depth+1)).collect::<Option<Vec<_>>>()?})),
  _=>{
   if before.pointer(p)==Some(after){return Some(subject(p));}
   // These are actual IR operation attributes, not application values.
   // Changed literals or identifiers require a distinct source experiment.
   let k=p.rsplit('/').next().unwrap_or("");
   if matches!(k,"op"|"operator"|"numeric"|"order"|"mode"|"inclusive")&&(after.is_string()||after.is_boolean()){Some(lit(after.clone()))}else{None}
  }
 }
}
fn guards(before:&Value,after:&Value,p:&str,copied:&BTreeSet<String>,out:&mut Vec<Value>,depth:u8)->Option<()>{
 if depth>32||out.len()>128{return None;}
 if copied.contains(p){
  // The actual original operand is an expression role, not a particular
  // historical literal or variable. Retain its complete destination value.
  out.push(json!({"op":"compare","operator":"in","args":[lit(json!("op")),{"op":"keys","value":subject(p)}]}));
  if before["op"].as_str().is_some_and(|op|op.starts_with("rust-token-")){
   out.push(eq(subject(&child(p,"op")),lit(before["op"].clone())));
   for k in ["operator","mode"]{if let Some(v)=before.get(k){out.push(eq(subject(&child(p,k)),lit(v.clone())));}}
  }
  return Some(());
 }
 match before{
  Value::Object(o)=>{
   if before["op"]=="match"{return None;}
   out.push(eq(json!({"op":"keys","value":subject(p)}),lit(json!(o.keys().collect::<Vec<_>>()))));
   if before["op"]=="const"{out.push(eq(subject(&child(p,"op")),lit(json!("const"))));return Some(());}
   for(k,v)in o{guards(v,after,&child(p,k),copied,out,depth+1)?;}
  },
  Value::Array(a)=>{out.push(eq(json!({"op":"length","value":subject(p)}),lit(json!(a.len()))));for(i,v)in a.iter().enumerate(){guards(v,after,&format!("{p}/{i}"),copied,out,depth+1)?;}},
  _=>{
   let k=p.rsplit('/').next().unwrap_or("");
   if matches!(k,"op"|"operator"|"numeric"|"order"|"mode"|"inclusive")||after.pointer(p)!=Some(before){
    // If a nonstructural source literal disappeared, its content is not a
    // portable mutation rule. Do not embed that historical value.
    if !matches!(k,"op"|"operator"|"numeric"|"order"|"mode"|"inclusive"){return None;}
    out.push(eq(subject(p),lit(before.clone())));
   }
  }
 }Some(())
}
fn transform(before:&Value,after:&Value)->Option<Value>{
 let mut paths=Vec::new();expression_paths(before,"",&mut paths,0);if paths.len()>512{return None;}
 let mut copied=BTreeSet::new();let output=construct(after,before,"",&paths,&mut copied,0)?;
 if copied.is_empty(){return None;}
 let mut conditions=Vec::new();guards(before,after,"",&copied,&mut conditions,0)?;
 if conditions.is_empty()||conditions.len()>128{return None;}
 let name=format!("observed_revision_{}",&sha(&json!([before,after]).to_string())[..24]);
 let program=json!({"schema":"asterion.program/1","numericPolicy":"strict-reference-v1","functions":{
  (name.clone()):{"parameters":["subject"],"body":{"op":"assert","condition":{"op":"and","items":conditions},"code":"original-source-revision-shape-mismatch","value":output}}},
  "body":{"op":"call","name":name,"args":[{"op":"input","path":"/subject"}]}});
 super::super::super::engineering::validate_owned_execution(&program).ok()?;Some(program)
}
fn run(program:&Value,input:&Value,grant:&Value,c:&AtomicBool)->R<Option<Value>>{
 stop(c)?;let result=super::super::super::continuation::run(program,input,&json!({"steps":grant["steps"].as_u64().unwrap_or(4096).min(4096),"memoryBytes":grant["memoryBytes"].as_u64().unwrap_or(64<<20)}),c)?;
 if result["state"]!="completed"{return Ok(None);}Ok(Some(result))
}
fn lower(source:&str,path:&str,symbol:&str,grant:&Value,c:&AtomicBool)->R<Option<Value>>{
 let op=if path.ends_with(".rs"){"cognition.engineering.rust.import"}else{return Ok(None);};
 match super::super::super::engineering::execute_cancelable(&json!({"operation":op,"source":source,"sourcePath":path,"entry":symbol,"grant":grant}),c){
  Ok(v)if v["state"]=="imported"&&v["program"].is_object()=>Ok(Some(v)),
  Err(e)if e.starts_with("E_CANCELLED")=>Err(e),_=>Ok(None)
 }
}
/// Revalidate complete original source bytes by replaying exact recorded
/// nonoverlapping text edits. No source text is fabricated to make a local
/// closure link, and no proposed-only compiler suggestion is treated as an
/// independently observed successful revision.
pub(super) fn discover(receipt:&Value,pointer:&str,grant:&Value,c:&AtomicBool)->R<Vec<(String,Value,Value)>>{
 if receipt["body"]["schema"]=="asterion.control.actual-qualified-compiler-revision-experience/1"{return compiler_revision(receipt,pointer,grant,c);}
 let schema=receipt["schema"].as_str().unwrap_or("");
 let differential=schema=="asterion.control.repository-differential-semantic-repair/1";
 let documentary=schema=="asterion.control.documented-repository-objective-repair/1";
 if !differential&&!documentary{return Ok(Vec::new());}
 if receipt["actualPublicSourceExecution"]!=true||receipt["productionActivationAuthorized"]!=false||receipt["externalEffectsAuthorized"]!=false{return Ok(Vec::new());}
 if differential&&receipt["allProspectiveMatched"]!=true{return Ok(Vec::new());}
 let tx=&receipt["actualSourceTransaction"];let Some(tx_pin)=pin(&tx["candidateDigest"])else{return Ok(Vec::new());};
 if tx["activationAuthorized"]!=false||receipt["frozenSourceCandidateDigest"]!=tx_pin{return Ok(Vec::new());}
 let Some(files)=tx["sourceEdits"].as_array().filter(|a|!a.is_empty()&&a.len()<=16)else{return Ok(Vec::new());};
 let Some(edits)=tx["sourceExpressionEdits"].as_array().filter(|a|!a.is_empty()&&a.len()<=32)else{return Ok(Vec::new());};
 let rows=if differential{&receipt["independentPublicObservationsAfterFreeze"]}else{&receipt["independentlyAuthoredOriginalAssertionsAfterFreeze"]};
 let Some(rows)=rows.as_array().filter(|a|!a.is_empty()&&a.len()<=1024)else{return Ok(Vec::new());};
 let mut names=BTreeMap::<String,usize>::new();for row in edits{if let Some(s)=row["originalSymbol"].as_str(){let set=edits.iter().filter(|r|r["originalSymbol"]==s).filter_map(|r|r["path"].as_str()).collect::<BTreeSet<_>>();names.insert(s.into(),set.len());}}
 let mut output=Vec::new();
 for (file_i,file)in files.iter().enumerate(){
  stop(c)?;let Some((path,before,after,before_pin,after_pin))=file["path"].as_str().zip(file["beforeSource"].as_str()).zip(file["afterSource"].as_str()).zip(pin(&file["beforeSha256"])).zip(pin(&file["afterSha256"])).map(|((((p,b),a),bp),ap)|(p,b,a,bp,ap))else{continue;};
  if !actual_path(path)||before.len()>128*1024||after.len()>128*1024||sha(before)!=before_pin||sha(after)!=after_pin||before==after{return Err("E_INTEGRITY: original revision bytes changed".into());}
  let mut spans=Vec::new();let mut symbols=BTreeSet::new();
  for e in edits.iter().filter(|e|e["path"]==path){
   let Some((a,z))=e["startByte"].as_u64().zip(e["endByte"].as_u64())else{return Err("E_INTEGRITY: original revision span".into());};
   let(a,z)=(usize::try_from(a).map_err(|_|"E_RESOURCE: original revision span")?,usize::try_from(z).map_err(|_|"E_RESOURCE: original revision span")?);
   let Some(old)=e["original"].as_str()else{return Err("E_INTEGRITY: original revision expression".into());};let Some(new)=e["replacement"].as_str()else{return Err("E_INTEGRITY: original revision replacement".into());};
   if a>=z||before.get(a..z)!=Some(old){return Err("E_INTEGRITY: original revision expression span changed".into());}
   if let Some(s)=e["originalSymbol"].as_str(){if names.get(s)==Some(&1){symbols.insert(s);}}
   spans.push((a,z,new));
  }
  spans.sort_by_key(|(a,_,_)|*a);if spans.is_empty()||spans.windows(2).any(|p|p[0].1>p[1].0){return Err("E_INTEGRITY: original source revision overlap".into());}
  let mut reproduced=before.to_owned();for &(a,z,replacement)in spans.iter().rev(){reproduced.replace_range(a..z,replacement);}
  if reproduced!=after{return Err("E_INTEGRITY: recorded exact source edits do not reproduce the frozen actual revision".into());}
  for symbol in symbols{
   stop(c)?;if output.len()>=8{return Ok(output);}
   let Some(old)=lower(before,path,symbol,grant,c)?else{continue;};let Some(new)=lower(after,path,symbol,grant,c)?else{continue;};
   let old_program=&old["program"];let new_program=&new["program"];
   if old["binding"]["originalDeclaredValueSignature"].is_null()||old["binding"]["originalDeclaredValueSignature"]!=new["binding"]["originalDeclaredValueSignature"]||old_program["functions"]!=new_program["functions"]{continue;}
   let Some(site_path)=site(&old_program["body"],&new_program["body"],"",0)else{continue;};
   let Some(old_expr)=old_program["body"].pointer(&site_path)else{continue;};let Some(new_expr)=new_program["body"].pointer(&site_path)else{continue;};
   let Some(program)=transform(old_expr,new_expr)else{continue;};
   // The portable transformation must reproduce the real frozen expression
   // before becoming a source operator. This is not yet a new task's fit.
   let Some(transform_replay)=run(&program,&json!({"subject":old_expr}),grant,c)?else{continue;};
   if transform_replay["result"]!=*new_expr{continue;}
   let mut corrected=Vec::new();let mut preserved=Vec::new();let mut invalid=false;let mut seen=BTreeSet::new();
   for (i,row)in rows.iter().enumerate().filter(|(_,r)|r["port"].as_str().and_then(|p|p.rsplit("::").next())==Some(symbol)).take(12){
    stop(c)?;if !differential&&row["inputNotUsedForSemanticFitting"]!=true{continue;}
    if row["matched"]!=true||row.get("input").is_none()||row.get("candidate").is_none()||row.get("expected").is_none()||row["candidate"]!=row["expected"]{invalid=true;break;}
    if !seen.insert(sha(&row["input"].to_string())){continue;}
    let Some(actual_before)=run(old_program,&row["input"],grant,c)?else{invalid=true;break;};
    let Some(actual_after)=run(new_program,&row["input"],grant,c)?else{invalid=true;break;};
    if actual_after["result"]!=row["candidate"]||differential&&row.get("before")!=Some(&actual_before["result"]){invalid=true;break;}
    let witness=json!({"originalOutcomePointer":format!("{pointer}/{}/{i}",if differential{"independentPublicObservationsAfterFreeze"}else{"independentlyAuthoredOriginalAssertionsAfterFreeze"}),
      "originalOutcomeContentSha256":sha(&row.to_string()),"actualBeforeResultSha256":sha(&actual_before["result"].to_string()),"actualAfterResultSha256":sha(&actual_after["result"].to_string()),
      "actualExpectedResultSha256":sha(&row["expected"].to_string()),"actualBeforeExecutionReceipt":actual_before["receipt"],"actualAfterExecutionReceipt":actual_after["receipt"]});
    if actual_before["result"]==row["expected"]{preserved.push(witness);}else{corrected.push(witness);}
    if !corrected.is_empty()&&!preserved.is_empty(){break;}
   }
   if invalid||corrected.is_empty()||preserved.is_empty(){continue;}
   let mut source_pins=BTreeSet::from([before_pin.to_owned(),after_pin.to_owned()]);
   for r in corrected.iter().chain(&preserved){if let Some(p)=pin(&r["originalOutcomeContentSha256"]){source_pins.insert(p.into());}}
   let evidence=json!({"observedRevisionTransform":true,"originalRevisionReceiptSchema":schema,"actualFrozenRevisionDigest":tx_pin,
     "actualSourceEditPointer":format!("{pointer}/actualSourceTransaction/sourceEdits/{file_i}"),"originalSourcePath":path,"originalCallable":symbol,
     "originalBeforeSourceSha256":before_pin,"originalAfterSourceSha256":after_pin,"additionalOriginalSourceContentPins":source_pins,
     "originalBeforeProgramContentSha256":sha(&old_program.to_string()),"originalAfterProgramContentSha256":sha(&new_program.to_string()),
     "originalChangedExpressionPath":format!("/body{site_path}"),"originalBeforeExpressionSha256":sha(&old_expr.to_string()),"originalAfterExpressionSha256":sha(&new_expr.to_string()),
     "actualSourceRevisionExpressionReplay":transform_replay["receipt"],"actualCorrectedIndependentOriginalOutcomes":corrected,"actualPreservedIndependentOriginalOutcomes":preserved,
     "inputTypes":{"/subject":"object"},"sourceRevisionOnlyProposal":true,"independentDestinationRepairQualificationEstablished":false,"actualCompilerOrSourcePublicationAuthorized":false});
   output.push((format!("{pointer}/actualSourceTransaction/sourceEdits/{file_i}"),program,evidence));
  }
 }
 Ok(output)
}

/// Parser-owned lexical syntax for a compiler diagnostic span that may not
/// lower as a pure callable before correction. Identifiers/literals are
/// original variable roles; only actual language syntax keywords and
/// punctuation may be introduced by the structural revision. Token trees
/// preserve joint punctuation and delimited structure without source text
/// generation or installation authority.
fn rust_tokens(source:&str)->Option<Value>{
 use proc_macro2::{Delimiter,Spacing,TokenTree,TokenStream};
 fn keyword(s:&str)->bool{matches!(s,"as"|"break"|"const"|"continue"|"crate"|"else"|"enum"|"extern"|"false"|"fn"|"for"|"if"|"impl"|"in"|"let"|"loop"|"match"|"mod"|"move"|"mut"|"pub"|"ref"|"return"|"self"|"Self"|"static"|"struct"|"super"|"trait"|"true"|"type"|"unsafe"|"use"|"where"|"while"|"async"|"await"|"dyn")}
 fn tree(t:TokenTree,depth:u8,count:&mut usize)->Option<Value>{
  *count+=1;if depth>12||*count>96{return None;}
  Some(match t{
   TokenTree::Ident(i)=>{let value=i.to_string();if keyword(&value){json!({"op":"rust-token-keyword","operator":value})}else{json!({"op":"rust-token-identifier","value":value})}},
   TokenTree::Literal(l)=>json!({"op":"rust-token-literal","value":l.to_string()}),
   TokenTree::Punct(p)=>json!({"op":"rust-token-punctuation","operator":p.as_char().to_string(),"mode":if p.spacing()==Spacing::Joint{"joint"}else{"alone"}}),
   TokenTree::Group(g)=>json!({"op":"rust-token-group","mode":match g.delimiter(){Delimiter::Parenthesis=>"parenthesis",Delimiter::Brace=>"brace",Delimiter::Bracket=>"bracket",Delimiter::None=>"none"},
    "items":g.stream().into_iter().map(|t|tree(t,depth+1,count)).collect::<Option<Vec<_>>>()?})
  })
 }
 let stream=source.parse::<TokenStream>().ok()?;let mut count=0;Some(json!({"op":"rust-token-sequence","items":stream.into_iter().map(|t|tree(t,0,&mut count)).collect::<Option<Vec<_>>>()?}))
}
fn compiler_revision(artifact:&Value,pointer:&str,grant:&Value,c:&AtomicBool)->R<Vec<(String,Value,Value)>>{
 stop(c)?;let b=&artifact["body"];let engine_digest=super::super::super::engineering::digest;
 if artifact["digest"]!=engine_digest("control.actual-qualified-compiler-revision-experience",b)?{return Err("E_INTEGRITY: actual successful compiler revision artifact changed".into());}
 let edge=&b["pendingRevisionEdge"];let e=&edge["body"];
 if edge["digest"]!=engine_digest("control.pending-actual-compiler-revision-edge",e)?||e["schema"]!="asterion.control.pending-actual-compiler-revision-edge/1"{return Err("E_INTEGRITY: exact prior compiler revision edge changed".into());}
 let before=&b["actualBeforeWorkerReceipt"];let after=&b["actualAfterWorkerReceipt"];
 if b["actualAdjacentCompilerFailureToSuccessObserved"]!=true||b["actualOriginalIndependentBehaviorChecksAllMatched"]!=true||
    b["externalEffectsAuthorized"]!=false||b["publicationAuthorized"]!=false||b["productionActivationAuthorized"]!=false||
    before["compilerExitCode"].as_i64().is_none_or(|x|x==0)||after["compilerExitCode"]!=0||b["actualIndependentAcceptanceCompilerExitCode"]!=0||
    before["workerReceiptSha256"]==after["workerReceiptSha256"]||before["workerReceiptSha256"]!=e["actualPriorFailedWorkerReceiptSha256"]||
    before["sourceManifest"]!=e["beforeSourceManifest"]||after["sourceManifest"]!=e["afterSourceManifest"]||
    before["generation"].as_u64().and_then(|v|v.checked_add(1))!=after["generation"].as_u64()||
    after["actualReportedProbeObservations"].as_array().is_none_or(|a|a.is_empty()||a.iter().any(|r|r["matched"]!=true)){return Ok(Vec::new());}
 // Only an isolated one-edit compiler edge supports attribution to this
 // local operation. Multi-edit compile success is not falsely split into
 // independently proven single edits.
 let (Some([edit]),Some([file]))=(e["exactSourceExpressionEdits"].as_array().map(Vec::as_slice),e["actualSourceTransaction"].as_array().map(Vec::as_slice))else{return Ok(Vec::new());};
 let Some(path)=file["path"].as_str().filter(|p|actual_path(p)&&p.ends_with(".rs"))else{return Ok(Vec::new());};
 if edit["path"]!=path{return Ok(Vec::new());}
 let Some((old,new))=file["beforeSource"].as_str().zip(file["afterSource"].as_str())else{return Ok(Vec::new());};
 let(Some(old_pin),Some(new_pin))=(pin(&file["beforeSha256"]),pin(&file["afterSha256"]))else{return Ok(Vec::new());};
 if sha(old)!=old_pin||sha(new)!=new_pin||e["beforeSourceManifest"][path]!=old_pin||e["afterSourceManifest"][path]!=new_pin{return Err("E_INTEGRITY: actual compiler revision source bytes changed".into());}
 let Some((start,end))=edit["startByte"].as_u64().zip(edit["endByte"].as_u64())else{return Ok(Vec::new());};
 let(start,end)=(start as usize,end as usize);
 let Some(replacement)=edit["replacement"].as_str()else{return Ok(Vec::new());};
 let Some(preimage)=edit["exactBefore"].as_str()else{return Ok(Vec::new());};
 if old.get(start..end)!=Some(preimage){return Err("E_INTEGRITY: actual compiler repair span changed".into());}
 let mut actual=old.to_owned();actual.replace_range(start..end,replacement);if actual!=new{return Err("E_INTEGRITY: compiler source edit does not produce actual successful revision".into());}
 let diagnostics=e["actualOriginalCompilerDiagnostics"]["diagnostics"].as_array().ok_or("E_SCOPE: actual original compiler diagnostic source spans")?;
 let mut corresponding=Vec::new();
 for (i,d)in diagnostics.iter().enumerate(){
  let Some(code)=d["compilerCode"].as_str().filter(|s|!s.is_empty())else{continue;};
  let Some((a,z))=d["startByte"].as_u64().zip(d["endByte"].as_u64())else{continue;};let(a,z)=(a as usize,z as usize);
  if d["path"]!=path||d["sourceSha256"]!=old_pin||d["extentVerifiedFromExactSource"]!=true||old.get(a..z)!=d["exactToken"].as_str(){continue;}
  if start>z||end<a{continue;}
  let lo=start.min(a);let hi=end.max(z);if hi-lo>512||lo==hi{continue;}
  let Some(snippet)=old.get(lo..hi)else{continue;};let mut edited=snippet.to_owned();edited.replace_range(start-lo..end-lo,replacement);
  let(Some(old_tokens),Some(new_tokens))=(rust_tokens(snippet),rust_tokens(&edited))else{continue;};
  if old_tokens==new_tokens{continue;}
  corresponding.push((i,code,old_tokens,new_tokens));
 }
 let [(diagnostic_index,code,old_tokens,new_tokens)]=corresponding.as_slice()else{return Ok(Vec::new());};
 let Some(mut program)=transform(old_tokens,new_tokens)else{return Ok(Vec::new());};
 let name=program["body"]["name"].as_str().ok_or("E_INVARIANT: original compiler token revision callable")?.to_owned();
 let f=&mut program["functions"][name.as_str()];let original_guard=f["body"]["condition"].take();
 f["body"]["condition"]=json!({"op":"and","items":[eq(json!({"op":"get","value":{"op":"var","name":"diagnostic"},"path":"/compilerCode"}),lit(json!(code))),original_guard]});
 f["parameters"].as_array_mut().ok_or("E_INVARIANT: source compiler revision lexical parameters")?.push(json!("diagnostic"));
 program["body"]["args"].as_array_mut().ok_or("E_INVARIANT: source compiler revision callable arguments")?.push(json!({"op":"input","path":"/diagnostic"}));
 super::super::super::engineering::validate_owned_execution(&program)?;
 let Some(replayed)=run(&program,&json!({"subject":old_tokens,"diagnostic":{"compilerCode":code}}),grant,c)?else{return Ok(Vec::new());};
 if replayed["result"]!=*new_tokens{return Ok(Vec::new());}
 let mut pins=BTreeSet::from([old_pin.to_owned(),new_pin.to_owned()]);
 for v in [before,after]{if let Some(p)=pin(&v["workerReceiptSha256"]){pins.insert(p.into());}}
 for (_,v)in b["actualIndependentOriginalSourceWitnesses"].as_object().into_iter().flatten(){let Some(p)=pin(v)else{return Err("E_INTEGRITY: original compiler revision independent source witness".into());};pins.insert(p.into());}
 let evidence=json!({"observedRevisionTransform":true,"originalRevisionReceiptSchema":b["schema"],"actualQualifiedCompilerRevisionDigest":artifact["digest"],
   "actualOriginalDiagnosticPointer":format!("{pointer}/body/pendingRevisionEdge/body/actualOriginalCompilerDiagnostics/diagnostics/{diagnostic_index}"),
   "actualSourceEditPointer":format!("{pointer}/body/pendingRevisionEdge/body/actualSourceTransaction/0"),"originalSourcePath":path,
   "originalBeforeSourceSha256":old_pin,"originalAfterSourceSha256":new_pin,"additionalOriginalSourceContentPins":pins,
   "actualOriginalCompilerDiagnosticCode":code,"actualPriorFailedWorkerReceiptSha256":before["workerReceiptSha256"],"actualSuccessfulWorkerReceiptSha256":after["workerReceiptSha256"],
   "actualOriginalTokenRevisionReplay":replayed["receipt"],"inputTypes":{"/subject":"object","/diagnostic":"object"},
   "requiresFreshDestinationCompilerAndIndependentBehaviorAssessment":true,"requiresExactPriorAndCurrentHostWorkerReceiptAuthentication":true,
   "sourceRevisionOnlyProposal":true,"independentDestinationRepairQualificationEstablished":false,"actualCompilerOrSourcePublicationAuthorized":false});
 Ok(vec![(format!("{pointer}/body/pendingRevisionEdge/body/actualSourceTransaction/0"),program,evidence)])
}
