//! Translate actual retained compiler/worker diagnostics to exact original
//! source evidence. Text locations are conservative; machine-applicable
//! suggestions are preserved as candidate edits, not automatic authority.
use super::{digest,nonempty,transfer_learning::Budget};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
pub(super) fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn source_path_ok(path:&str)->bool{!path.is_empty()&&!path.starts_with('/')&&!path.contains('\\')&&!path.chars().any(char::is_control)&&!path.split('/').any(|p|matches!(p,""|"."|".."))}
fn source_cost(path:&str,source:&str)->u64{(path.len()as u64).saturating_mul(2).saturating_add(source.len()as u64).saturating_add(384)}
fn account_source(resident:&mut u64,path:&str,source:&str,b:&mut Budget,c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact compiler source inventory acquisition".into());}if !source_path_ok(path){return Err("E_INTEGRITY: original compiler source path not canonical".into());}*resident=resident.saturating_add(source_cost(path,source));if resident.saturating_mul(4)>b.memory_limit(){return Err("E_RESOURCE: exact compiler source inventory exceeds admitted resident memory; renew source grant".into());}b.spend(1,(source.len()as u64/64).saturating_add(1))}
/// Source extent is governed by actual admitted bytes and renewable native
/// work, not the number of source files. Source paths and existing hashes
/// remain exact; missing generated hashes are admitted only when explicitly
/// reconstructing a reviewed source inventory prior to its first freeze.
pub(super) fn sources_admitted(rows:&Value,b:&mut Budget,c:&AtomicBool,allow_missing_pins:bool)->Result<BTreeMap<String,String>,String>{
 let a=rows.as_array().filter(|x|!x.is_empty()).ok_or("E_SCOPE: exact source manifest rows")?;let mut f=BTreeMap::new();let mut resident=0u64;for row in a{let path=row["path"].as_str().ok_or("E_SCOPE: exact original source path")?;let source=row["source"].as_str().ok_or("E_SCOPE: exact source bytes")?;account_source(&mut resident,path,source,b,c)?;
  if !(allow_missing_pins&&row.get("sha256").is_none())&&row["sha256"]!=sha(source)||f.insert(path.to_owned(),source.to_owned()).is_some(){return Err("E_INTEGRITY: source path or byte digest changed".into());}
 }Ok(f)
}
/// The exact source map is already hash-checked. Recheck total added source
/// memory after applying a reviewed transaction, without packing/cloning it.
pub(super) fn verify_admitted_source_map(files:&BTreeMap<String,String>,b:&mut Budget,c:&AtomicBool)->Result<(),String>{if files.is_empty(){return Err("E_SCOPE: exact admitted compiler source map empty".into());}let mut resident=0;for(path,source)in files{account_source(&mut resident,path,source,b,c)?;}Ok(())}
pub(super) fn manifest(f:&BTreeMap<String,String>)->BTreeMap<String,String>{f.iter().map(|(k,s)|(k.clone(),sha(s))).collect()}
pub(super) fn pack(f:&BTreeMap<String,String>)->Value{json!(f.iter().map(|(k,s)|json!({"path":k,"source":s,"sha256":sha(s)})).collect::<Vec<_>>())}
fn resolve(path:&str,f:&BTreeMap<String,String>)->Option<String>{
 let path=path.trim().trim_matches('"').replace('\\',"/");let p=path.strip_prefix("file://").unwrap_or(&path);
 if f.contains_key(p){return Some(p.into());}
 let matches=f.keys().filter(|k|p.strip_suffix(k.as_str()).is_some_and(|s|s.ends_with('/'))||k.strip_suffix(p).is_some_and(|s|s.ends_with('/'))).collect::<Vec<_>>();
 if matches.len()==1{Some(matches[0].clone())}else{None}
}
fn valid_ident(s:&str)->bool{!s.is_empty()&&s.len()<=128&&s.bytes().next().is_some_and(|b|b.is_ascii_alphabetic()||b==b'_')&&s.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'_')}
fn line_range(s:&str,line:usize)->Option<(usize,usize)>{if line==0{return None;}let mut at=0;for(i,r)in s.split_inclusive('\n').enumerate(){if i+1==line{return Some((at,at+r.len()));}at+=r.len();}None}
fn identifier_span(source:&str,line:usize,name:&str,col:Option<usize>)->Option<(usize,usize)>{
 if !valid_ident(name){return None;}let(a,z)=line_range(source,line)?;let text=source.get(a..z)?;let mut choices=vec![];
 for(i,_)in text.match_indices(name){let end=i+name.len();let before=text[..i].chars().next_back();let after=text[end..].chars().next();if before.is_none_or(|x|!x.is_ascii_alphanumeric()&&x!='_')&&after.is_none_or(|x|!x.is_ascii_alphanumeric()&&x!='_'){choices.push((a+i,a+end));}}
 if choices.len()==1{return choices.pop();}
 // A reported column may be byte- or character-based. Only accept it if
 // both interpretations designate the same exact source identifier.
 if let Some(col)=col.filter(|x|*x>0){let byte=a+col-1;let char_offset=text.char_indices().nth(col-1).map(|(i,_)|a+i);if char_offset==Some(byte){return choices.into_iter().find(|(i,z)|*i<=byte&&byte<*z);}}None
}
fn quoted_names(s:&str)->Vec<String>{let mut out=vec![];for delimiter in ['\'','"','`']{let parts=s.split(delimiter).collect::<Vec<_>>();for i in (1..parts.len()).step_by(2){if i+1<parts.len(){let name=parts[i];if valid_ident(name)&&!out.iter().any(|x|x==name){out.push(name.into());}}}}out}
fn token_diag(path:&str,source:&str,line:usize,col:Option<usize>,message:&str,name:&str,kind:&str)->Option<Value>{let(a,z)=identifier_span(source,line,name,col)?;Some(json!({"path":path,"sourceSha256":sha(source),"kind":kind,"startByte":a,"endByte":z,"exactToken":name,"compilerMessage":message,"sourceLine":line,"extentVerifiedFromExactSource":true}))}
fn machine_spans(d:&Value,f:&BTreeMap<String,String>)->Vec<Value>{
 let mut out=vec![];for r in d["spans"].as_array().into_iter().flatten(){let Some(replacement)=r["suggested_replacement"].as_str()else{continue;};if r["suggestion_applicability"]!="MachineApplicable"||replacement.len()>16384{return vec![];}
 let Some(path)=r["file_name"].as_str().and_then(|p|resolve(p,f))else{return vec![];};let Some((a,z))=r["byte_start"].as_u64().zip(r["byte_end"].as_u64())else{return vec![];};let source=&f[&path];let Some(before)=source.get(a as usize..z as usize)else{return vec![];};
 out.push(json!({"path":path,"sourceSha256":sha(source),"startByte":a,"endByte":z,"exactToken":before,"suggestedReplacement":replacement,"compilerApplicability":"MachineApplicable","compilerMessage":d["message"],"sourceOwned":true}));}
 out
}
fn related_rust_source_evidence(d:&Value,f:&BTreeMap<String,String>,out:&mut Vec<Value>){
 for r in d["spans"].as_array().into_iter().flatten(){let message=d["message"].as_str().unwrap_or("");let label=r["label"].as_str().unwrap_or("");if ![message,label].iter().any(|s|s.contains("defined here")&&(s.contains("function")||s.contains("method"))){continue;}let Some(path)=r["file_name"].as_str().and_then(|s|resolve(s,f))else{continue;};let Some((a,z))=r["byte_start"].as_u64().zip(r["byte_end"].as_u64())else{continue;};let Some(before)=f[&path].get(a as usize..z as usize)else{continue;};let row=json!({"path":path,"sourceSha256":sha(&f[&path]),"startByte":a,"endByte":z,"exactToken":before,"isPrimary":r["is_primary"],"compilerSpanLabel":r["label"],"compilerRelatedMessage":d["message"],"compilerRelatedLevel":d["level"],"extentVerifiedFromExactSource":true});if !out.contains(&row){out.push(row);}}
 for child in d["children"].as_array().into_iter().flatten(){related_rust_source_evidence(child,f,out);}
}
fn rust_record(d:&Value,f:&BTreeMap<String,String>,out:&mut Vec<Value>,suggestions:&mut Vec<Value>){
 if d["level"]!="error"&&d["level"]!="help"&&d["level"]!="note"{return;}
 let spans=machine_spans(d,f);if !spans.is_empty(){suggestions.push(json!({"diagnosticCode":d["code"]["code"],"compilerMessage":d["message"],"atomicMachineApplicableSourceEdits":spans}));}
 if d["level"]=="error"{let message=d["message"].as_str().unwrap_or("");let unresolved=d["code"]["code"]=="E0425"||d["code"]["code"]=="E0432"||d["code"]["code"]=="E0433"||message.contains("cannot find");
 for r in d["spans"].as_array().into_iter().flatten().filter(|r|r["is_primary"]==true){let Some(path)=r["file_name"].as_str().and_then(|s|resolve(s,f))else{continue;};let Some((a,z))=r["byte_start"].as_u64().zip(r["byte_end"].as_u64())else{continue;};let Some(before)=f[&path].get(a as usize..z as usize)else{continue;};
 let mut row=json!({"path":path,"sourceSha256":sha(&f[&path]),"kind":if unresolved&&valid_ident(before){"unresolved-symbol"}else{"compiler-syntax-or-type-diagnostic"},"startByte":a,"endByte":z,"exactToken":before,"compilerMessage":message,"compilerCode":d["code"]["code"],"extentVerifiedFromExactSource":true});if matches!(d["code"]["code"].as_str(),Some("E0061"|"E0308")){let mut related=vec![];related_rust_source_evidence(d,f,&mut related);row["actualExactRelatedCompilerSourceEvidence"]=json!(related);}out.push(row);}}
 for child in d["children"].as_array().into_iter().flatten(){rust_record(child,f,out,suggestions);}
}
fn colon_location(text:&str,f:&BTreeMap<String,String>)->Option<(String,usize,Option<usize>,String)>{
 let mut matches=BTreeSet::new();
 for path in f.keys(){let filename=path.rsplit('/').next().unwrap_or(path);for(i,matched)in text.match_indices(path).chain(text.match_indices(filename)){let suffix=&text[i+matched.len()..];
 let prefix=&text[..i+matched.len()];let actual=resolve(prefix.trim().trim_start_matches("e: ").trim_start_matches("w: "),f).or_else(||resolve(matched,f));let Some(actual)=actual else{continue;};
 if let Some(rest)=suffix.strip_prefix('('){if let Some((inside,tail))=rest.split_once(')'){if let Some((a,b))=inside.split_once(','){if let(Ok(line),Ok(col))=(a.trim().parse::<usize>(),b.trim().parse::<usize>()){matches.insert((actual.clone(),line,Some(col),tail.trim_start_matches(':').trim().to_owned()));}}}continue;}
 if let Some(rest)=suffix.strip_prefix(':'){let Some((line,tail))=rest.split_once(':')else{continue;};let Ok(line)=line.trim().parse::<usize>()else{continue;};
 let (col,message)=if let Some((a,b))=tail.split_once(':'){if let Ok(c)=a.trim().parse::<usize>(){(Some(c),b.trim().to_owned())}else{(None,tail.trim().to_owned())}}else{(None,tail.trim().to_owned())};matches.insert((actual,line,col,message));}
 }}if matches.len()==1{matches.into_iter().next()}else{None}
}
fn textual(raw:&str,compiler:&str,f:&BTreeMap<String,String>,out:&mut Vec<Value>,unknown:&mut Vec<Value>){
 let lines=raw.lines().collect::<Vec<_>>();for(i,line)in lines.iter().enumerate(){let Some((path,n,col,message))=colon_location(line,f)else{continue;};
 if !message.to_ascii_lowercase().contains("error")&&!line.starts_with("e:")&&!message.contains("Unresolved reference"){continue;}
 let context=lines.iter().skip(i+1).take(4).copied().collect::<Vec<_>>().join("\n");let mut names=quoted_names(&message);
 if message.contains("cannot find symbol"){for r in context.lines(){if let Some(s)=r.trim().strip_prefix("symbol:"){let parts=s.split_whitespace().collect::<Vec<_>>();if let Some(n)=parts.get(1).map(|x|x.split('(').next().unwrap_or(x)).filter(|x|valid_ident(x)){names.push(n.into());}}}}
 if let Some(s)=message.split("Unresolved reference:").nth(1){let n=s.trim().split_whitespace().next().unwrap_or("").trim_matches('\'');if valid_ident(n){names.push(n.into());}}
 names.sort();names.dedup();let unresolved=message.contains("cannot find")||message.contains("Cannot find")||message.contains("Unresolved reference")||message.contains("undeclared")||message.contains("unknown type name")||message.contains("not declared");
 // The compiler's retained source line is authoritative; exact lexical
 // identity must be unique at that actual location.
 let mut candidates=names.iter().filter_map(|name|token_diag(&path,&f[&path],n,col,&message,name,if unresolved{"unresolved-symbol"}else{"compiler-syntax-or-type-diagnostic"})).collect::<Vec<_>>();
 if candidates.len()==1{out.push(candidates.remove(0));}else{unknown.push(json!({"compiler":compiler,"path":path,"line":n,"column":col,"diagnosticText":message,"retainedContext":context,"exactSymbolSpanUnresolved":true}));}}
 if compiler=="python"{let mut current=None;for line in lines{let t=line.trim();if let Some(rest)=t.strip_prefix("File \""){if let Some((path,tail))=rest.split_once("\", line "){if let Some(p)=resolve(path,f){if let Some(n)=tail.split(|c:char|!c.is_ascii_digit()).next().and_then(|s|s.parse::<usize>().ok()){current=Some((p,n));}}}}
 if t.starts_with("NameError:")||t.starts_with("ImportError:"){if let Some((p,n))=&current{let names=quoted_names(t);let mut candidates=names.iter().filter_map(|name|token_diag(p,&f[p],*n,None,t,name,"unresolved-symbol")).collect::<Vec<_>>();if candidates.len()==1{out.push(candidates.remove(0));}}}}}
}
/// Rust's ordinary retained human diagnostics are useful when a trusted
/// worker did not emit JSON. A help diff is a source candidate only when
/// the exact complete old source line is present and the replacement can
/// be projected to one bounded original byte edit. No command, location
/// outside the frozen source manifest, or candidate self-report is followed.
fn rust_human_location(line:&str,f:&BTreeMap<String,String>)->Option<(String,usize,usize)>{
 let text=line.trim().strip_prefix("-->")?.trim();let(pathline,col)=text.rsplit_once(':')?;let(path,line)=pathline.rsplit_once(':')?;
 Some((resolve(path,f)?,line.parse().ok()?,col.parse().ok()?))
}
fn rust_diff_line(line:&str,sign:char)->Option<(usize,&str)>{
 let text=line.trim_start();let n=text.bytes().take_while(|b|b.is_ascii_digit()).count();if n==0{return None;}
 let line=text[..n].parse().ok()?;let tail=text[n..].trim_start();let tail=tail.strip_prefix(sign)?.strip_prefix(' ')?;Some((line,tail))
}
fn exact_line_edit(file:&str,src:&str,line:usize,before:&str,after:&str,code:&str,message:&str)->Option<Value>{
 let(a,z)=line_range(src,line)?;let original=src.get(a..z)?.trim_end_matches(['\r','\n']);if original!=before||before==after||after.len()>32768{return None;}
 let mut prefix=before.bytes().zip(after.bytes()).take_while(|(a,b)|a==b).count();while !before.is_char_boundary(prefix)||!after.is_char_boundary(prefix){prefix=prefix.saturating_sub(1);}
 let mut suffix=before[prefix..].bytes().rev().zip(after[prefix..].bytes().rev()).take_while(|(a,b)|a==b).count();while !before.is_char_boundary(before.len()-suffix)||!after.is_char_boundary(after.len()-suffix){suffix=suffix.saturating_sub(1);}
 let old=before.get(prefix..before.len()-suffix)?;let new=after.get(prefix..after.len()-suffix)?;if old.len()>4096||new.len()>4096{return None;}
 Some(json!({"path":file,"sourceSha256":sha(src),"sourceLine":line,"startByte":a+prefix,"endByte":a+before.len()-suffix,"exactToken":old,"suggestedReplacement":new,"compilerApplicability":"ExactHumanReadableCandidateOnly","compilerDiagnosticCode":code,"compilerMessage":message,"actualFullOriginalLineSha256":sha(before),"exactFullOriginalLineRevalidated":true,"candidateOnly":true}))
}
fn rust_human(raw:&str,files:&BTreeMap<String,String>,out:&mut Vec<Value>,suggestions:&mut Vec<Value>,unknown:&mut Vec<Value>,c:&AtomicBool)->Result<(),String>{
 let lines=raw.lines().collect::<Vec<_>>();let mut i=0;
 while i<lines.len(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: exact original human compiler diagnostics".into());}
  let first=lines[i].trim();if !first.starts_with("error[")&&!first.starts_with("error:"){i+=1;continue;}
  let code=first.strip_prefix("error[").and_then(|v|v.split(']').next()).unwrap_or("compiler-error");let message=first.split_once(':').map(|(_,m)|m.trim()).unwrap_or(first);
  let start=i;i+=1;while i<lines.len(){let t=lines[i].trim();if t.starts_with("error[")||t.starts_with("error:")||t.starts_with("warning:")||t.starts_with("warning["){break;}i+=1;}
  let block=&lines[start+1..i];let Some((path,line,col))=block.iter().find_map(|l|rust_human_location(l,files))else{continue;};let src=&files[&path];
  let unresolved=matches!(code,"E0425"|"E0432"|"E0433")||message.contains("cannot find");let mut names=quoted_names(message);names.sort();names.dedup();let mut candidates=names.iter().filter_map(|name|token_diag(&path,src,line,Some(col),message,name,if unresolved{"unresolved-symbol"}else{"compiler-syntax-or-type-diagnostic"})).collect::<Vec<_>>();
  if candidates.len()==1{let mut d=candidates.remove(0);d["compilerDiagnosticCode"]=json!(code);out.push(d);}else if let Some((a,z))=line_range(src,line){unknown.push(json!({"path":path,"sourceSha256":sha(src),"sourceLine":line,"sourceColumn":col,"compilerDiagnosticCode":code,"compilerMessage":message,"actualOriginalLineSha256":sha(&src[a..z]),"exactSymbolSpanUnresolved":true,"wholeOriginalSourceLineIsNotAnEditAuthorization":true}));}
  let mut help=false;let mut pending:Option<(usize,&str)>=None;let mut group=Vec::new();
  for line_text in block{
   let trimmed=line_text.trim_start();if trimmed.starts_with("help:"){if !group.is_empty(){suggestions.push(json!({"diagnosticCode":code,"atomicExactHumanReadableCandidateEdits":std::mem::take(&mut group),"candidateOnly":true}));}help=true;pending=None;continue;}
   if trimmed.starts_with("note:"){if !group.is_empty(){suggestions.push(json!({"diagnosticCode":code,"atomicExactHumanReadableCandidateEdits":std::mem::take(&mut group),"candidateOnly":true}));}help=false;pending=None;continue;}
   if !help{continue;}
   if let Some((n,before))=rust_diff_line(line_text,'-'){pending=Some((n,before));continue;}
   if let Some((n,after))=rust_diff_line(line_text,'+'){if let Some((old_n,before))=pending.take(){if n==old_n{if let Some(edit)=exact_line_edit(&path,src,n,before,after,code,message){group.push(edit);continue;}}group.clear();help=false;}}
  }
  if !group.is_empty(){suggestions.push(json!({"diagnosticCode":code,"atomicExactHumanReadableCandidateEdits":group,"candidateOnly":true}));}
 }
 Ok(())
}
pub(super) fn normalize(observation:&Value,files:&BTreeMap<String,String>,b:&mut Budget,c:&AtomicBool)->Result<Value,String>{
 let compiler=nonempty(observation,"compiler")?;let raw=observation["diagnosticText"].as_str().ok_or("E_SCOPE: exact retained compiler diagnostic text")?;if observation["sourceManifest"]!=json!(manifest(files))||observation["diagnosticSha256"]!=sha(&raw)||observation["exitCode"].as_i64().is_none()||raw.len()>2*1024*1024{return Err("E_INTEGRITY: exact compiler observation source/log bytes required".into());}
 let mut diagnostics=vec![];let mut machine=vec![];let mut human=vec![];let mut unresolved=vec![];b.spend(1,(raw.len()/32+1)as u64)?;
 if matches!(compiler.as_str(),"rustc"|"cargo"){for line in raw.lines(){if c.load(Ordering::Acquire){return Err("E_CANCELLED: compiler diagnostic normalization".into());}if let Ok(v)=serde_json::from_str::<Value>(line){let message=if v["reason"]=="compiler-message"{&v["message"]}else{&v};if message["spans"].is_array(){rust_record(message,files,&mut diagnostics,&mut machine);}}}rust_human(&raw,files,&mut diagnostics,&mut human,&mut unresolved,c)?;}
 else if matches!(compiler.as_str(),"javac"|"kotlinc"|"tsc"|"clang"|"gcc"|"g++"|"clang++"|"python"){textual(&raw,&compiler,files,&mut diagnostics,&mut unresolved);}
 else{unresolved.push(json!({"compiler":compiler,"reason":"unadmitted compiler diagnostic format"}));}
 if diagnostics.is_empty()&&machine.is_empty()&&human.is_empty()&&observation["exitCode"]!=0{unresolved.push(json!({"compiler":compiler,"reason":"compiler failed without an admitted exact source diagnostic"}));}let mut seen=BTreeSet::new();diagnostics.retain(|d|seen.insert(d.to_string()));let mut seen=BTreeSet::new();machine.retain(|d|seen.insert(d.to_string()));
 Ok(json!({"schema":"asterion.control.source-bound-compiler-diagnostics/1","compiler":compiler,"compilerExitCode":observation["exitCode"],"exactSourceManifest":manifest(files),"diagnosticSha256":observation["diagnosticSha256"],"diagnostics":diagnostics,"atomicMachineApplicableSuggestionGroups":machine,"atomicExactHumanReadableCompilerCandidateGroups":human,"humanReadableCompilerCandidateEditsAreNotMachineApplicableOrIndependentlyVerified":true,"unresolvedDiagnostics":unresolved,"diagnosticTranscriptComplete":observation["diagnosticTranscriptComplete"]==true,"nativeCompilerInvoked":false,"actualWorkerReceiptAuthenticatedByNative":false,"normalizationDigest":digest("control.source-bound-compiler-diagnostics",&json!([observation["diagnosticSha256"],manifest(files)]))?}))
}
