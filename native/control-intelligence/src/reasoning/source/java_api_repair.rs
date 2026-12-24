//! Compiler-feedback-driven source adaptation. Candidate construction uses
//! exact compiler diagnostics and dependency signatures, not a catalog of
//! application-specific repairs. The generic iterator lowering preserves the
//! original loop's body and one-time receiver evaluation.
use super::{tokens,pairs,Token};
use crate::cognition::engineering::{digest,resident_bytes};
use serde_json::{json,Value};use std::{collections::{BTreeMap,BTreeSet},sync::atomic::{AtomicBool,Ordering}};
fn sha(s:&str)->String{asterion_store::persistence::hash(s.as_bytes())}
fn check(c:&AtomicBool)->Result<(),String>{if c.load(Ordering::Acquire){Err("E_CANCELLED: compiler feedback source adaptation".into())}else{Ok(())}}
fn required_text<'a>(v:&'a Value,k:&str)->Result<&'a str,String>{v[k].as_str().filter(|s|!s.is_empty()).ok_or_else(||format!("E_INPUT: compiler feedback {k} missing"))}
fn canonical(path:&str)->bool{!path.is_empty()&&!path.starts_with('/')&&!path.contains('\\')&&path.split('/').all(|s|!s.is_empty()&&s!="."&&s!="..")}
fn same_type(a:&str,b:&str)->bool{a==b||a.rsplit('.').next()==b.rsplit('.').next()}
fn lexical(name:&str)->BTreeSet<String>{
 let mut pieces=vec![];let mut current=String::new();
 for c in name.chars(){if c.is_alphanumeric(){if c.is_uppercase()&&!current.is_empty(){pieces.push(std::mem::take(&mut current));}current.extend(c.to_lowercase());}else if !current.is_empty(){pieces.push(std::mem::take(&mut current));}}
 if !current.is_empty(){pieces.push(current);}pieces.into_iter().map(|mut p|{if p.ends_with("ies")&&p.len()>3{p.truncate(p.len()-3);p.push('y');}else if p.ends_with('s')&&p.len()>3&&!p.ends_with("ss"){p.pop();}p}).collect()
}
#[derive(Clone,Debug)]
struct Diagnostic{path:String,line:usize,method:String,receiver:String,owner:String,text:String}
fn diagnostics(raw:&str)->Vec<Diagnostic>{
 let lines=raw.lines().collect::<Vec<_>>();let mut result=vec![];
 for(i,line)in lines.iter().enumerate(){
  let Some(prefix)=line.strip_suffix(": error: cannot find symbol")else{continue;};
  let Some((path,line_number))=prefix.rsplit_once(':')else{continue;};let Ok(line_number)=line_number.parse::<usize>()else{continue;};
  let end=(i+1..lines.len()).find(|&j|lines[j].contains(": error:")).unwrap_or(lines.len());let mut method=None;let mut receiver=None;let mut owner=None;
  for row in &lines[i+1..end]{
   if let Some(value)=row.trim().strip_prefix("symbol:").map(str::trim).and_then(|v|v.strip_prefix("method ")).and_then(|v|v.strip_suffix("()")){method=Some(value.to_owned());}
   if let Some(value)=row.trim().strip_prefix("location:").map(str::trim).and_then(|v|v.strip_prefix("variable ")){if let Some((r,t))=value.split_once(" of type "){receiver=Some(r.trim().to_owned());owner=Some(t.trim().to_owned());}}
  }
  if let(Some(method),Some(receiver),Some(owner))=(method,receiver,owner){result.push(Diagnostic{path:path.to_owned(),line:line_number,method,receiver,owner,text:lines[i..end].join("\n")});}
 }result
}
#[derive(Clone)]
struct Method{name:String,element:String,declaration:String,artifact:String,owner:String}
fn available(q:&Value,d:&Diagnostic)->Result<Vec<Method>,String>{
 let mut methods=vec![];
 for item in q["dependencySignatures"].as_array().ok_or("E_INPUT: actual dependency signature observations")?{
  let owner=required_text(item,"class")?;let raw=required_text(item,"javap")?;let hash=required_text(item,"artifactSha256")?;
  if hash.len()!=64||!hash.bytes().all(|b|b.is_ascii_hexdigit())||item["signatureSha256"]!=sha(raw){return Err("E_REVISION: dependency signature source identity changed".into());}
  if !same_type(owner,&d.owner){continue;}
  if !raw.lines().any(|line|line.contains(&format!("class {owner}"))||line.contains(&format!("interface {owner}"))){return Err("E_REVISION: dependency signature declaring class does not match".into());}
  for line in raw.lines(){
   let Some(rest)=line.trim().strip_prefix("public java.util.Iterator<")else{continue;};let Some((element,tail))=rest.split_once("> ")else{continue;};let Some((name,after))=tail.split_once("()")else{continue;};
   if !after.starts_with(';')&&!after.starts_with(" throws "){continue;}
   if !element.chars().all(|c|c.is_alphanumeric()||matches!(c,'.'|'$'|'_'))||!name.chars().all(|c|c.is_alphanumeric()||matches!(c,'_'|'$')){continue;}
   methods.push(Method{name:name.to_owned(),element:element.to_owned(),declaration:line.trim().to_owned(),artifact:hash.to_owned(),owner:owner.to_owned()});
  }
 }Ok(methods)
}
struct Edit{start:usize,end:usize,replacement:String,evidence:Value}
fn loop_candidate(source:&str,t:&[Token],p:&BTreeMap<usize,usize>,d:&Diagnostic,methods:&[Method])->Result<Option<Edit>,String>{
 let mut candidates=vec![];
 for(i,tok)in t.iter().enumerate(){
  if tok.word!="for"||t.get(i+1).is_none_or(|v|v.word!="("){continue;}
  let Some(&close)=p.get(&(i+1))else{continue;};
  let Some(colon)=(i+2..close).find(|&n|t[n].word==":")else{continue;};
  // This generic lowering only admits a simple exact zero-argument
  // receiver call in an enhanced loop, never an arbitrary code replacement.
  if colon<i+4||close!=colon+6||t[colon+1].word!=d.receiver||t[colon+2].word!="."||t[colon+3].word!=d.method||t[colon+3].line!=d.line||t[colon+4].word!="("||t[colon+5].word!=")"{continue;}
  let variable=&t[colon-1];if !variable.identifier{continue;}
  let declaration=&source[t[i+2].byte..variable.end];let typ=t[i+2..colon-1].iter().filter(|x|x.word!="final").map(|x|x.word.as_str()).collect::<String>();
  if typ.is_empty()||(!typ.chars().all(|ch|ch.is_alphanumeric()||matches!(ch,'.'|'_'|'$'))){continue;}
  let wanted=lexical(&d.method);let mut ranked=methods.iter().filter_map(|m|{
   if m.name==d.method||!(typ=="var"||same_type(&m.element,&typ)){return None;}
   let offered=lexical(&m.name);let common=wanted.intersection(&offered).count();if common==0{return None;}
   Some((common,offered.len().abs_diff(wanted.len()),m))
  }).collect::<Vec<_>>();
  ranked.sort_by(|a,b|b.0.cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.name.cmp(&b.2.name)));
  let Some((common,difference,method))=ranked.first().copied()else{continue;};
  if ranked.get(1).is_some_and(|r|r.0==common&&r.1==difference){continue;} // unresolved semantic tie, not fabricated certainty
  let body_start=close+1;let Some(body_tok)=t.get(body_start)else{continue;};
  let (body_end,interior)=if body_tok.word=="{"{
   let Some(&end)=p.get(&body_start)else{continue;};(end,&source[body_tok.end..t[end].byte])
  }else{
   if matches!(body_tok.word.as_str(),"if"|"for"|"while"|"do"|"try"|"switch"|"synchronized"|"{"){continue;}
   let mut at=body_start;let mut end=None;
   while at<t.len(){if t[at].word==";"{end=Some(at);break;}if matches!(t[at].word.as_str(),"("|"["|"{"){at=p.get(&at).copied().unwrap_or(at)+1;}else if matches!(t[at].word.as_str(),"}"|")"){break;}else{at+=1;}}
   let Some(end)=end else{continue;};(end,&source[body_tok.byte..t[end].end])
  };
  let used=t.iter().filter(|x|x.identifier).map(|x|x.word.as_str()).collect::<BTreeSet<_>>();
  let cursor=(0usize..).map(|n|format!("__controlIterator{n}")).find(|s|!used.contains(s.as_str())).ok_or("E_RESOURCE: fresh Java iterator scope")?;
  let replacement=format!("for (java.util.Iterator<{}> {cursor} = {}.{}(); {cursor}.hasNext();) {{ {declaration} = {cursor}.next(); {interior} }}",method.element,d.receiver,method.name);
  let start=tok.byte;let end=t[body_end].end;let proof=json!({"failedMethod":d.method,"receiver":d.receiver,"receiverType":d.owner,"compilerLine":d.line,"compilerDiagnostic":d.text,"replacementMethod":method.name,"availableSignature":method.declaration,"dependencyClass":method.owner,"dependencyArtifactSha256":method.artifact,"lexicalRoleOverlap":common,"iteratorElementType":method.element,"originalLoopVariableDeclaration":declaration,"originalBodySha256":sha(interior),"originalBodyPreserved":true,"receiverEvaluatedOnce":true,"freshCursor":cursor,"semanticEquivalenceEstablished":false});
  candidates.push(Edit{start,end,replacement,evidence:proof});
 }
 if candidates.len()!=1{return Ok(None);}Ok(candidates.pop())
}
pub(crate) fn propose(q:&Value,c:&AtomicBool)->Result<Value,String>{
 let snapshot=&q["snapshot"];let observation=&q["compilerObservation"];let files=snapshot["files"].as_array().ok_or("E_INPUT: exact original source snapshot")?;
 let raw=required_text(observation,"diagnosticText")?;
 if observation["compiler"]!="javac"||observation["exitCode"].as_i64().is_none_or(|v|v==0)||observation["diagnosticSha256"]!=sha(raw){return Err("E_INTEGRITY: exact failed compiler observation required".into());}
 let memory=q["grant"]["memoryBytes"].as_u64().unwrap_or(64<<20);if resident_bytes(q)?.saturating_mul(4)>memory{return Err("E_RESOURCE: compiler feedback source exceeds physical grant".into());}
 let mut map=BTreeMap::new();for f in files{check(c)?;let path=required_text(f,"path")?;let source=required_text(f,"source")?;let hash=sha(source);if !canonical(path)||map.insert(path,source).is_some()||f["sha256"]!=hash||observation["sourcePins"][path]!=hash{return Err("E_REVISION: compiler snapshot source pins changed".into());}}
 let parsed=diagnostics(raw);let mut unresolved=vec![];let mut edits=BTreeMap::<&str,Vec<Edit>>::new();
 let expected_count=raw.lines().filter(|l|l.contains(": error:")).count();
 for d in &parsed{check(c)?;let choices=map.iter().filter(|(p,_)|d.path==**p||d.path.ends_with(&format!("/{p}"))).collect::<Vec<_>>();
  if choices.len()!=1{unresolved.push(json!({"diagnostic":d.text,"reason":"compiler path identity ambiguous"}));continue;}
  let (&path,&source)=choices[0];let t=tokens(source,"java",c)?;let paired=pairs(&t)?;let methods=available(q,d)?;
  if let Some(e)=loop_candidate(source,&t,&paired,d,&methods)?{edits.entry(path).or_default().push(e);}
  else{unresolved.push(json!({"diagnostic":d.text,"reason":"no unique typed, lexically corresponding iterator adaptation"}));}
 }
 if expected_count>parsed.len(){unresolved.push(json!({"reason":"additional compiler diagnostic types not admitted","count":expected_count-parsed.len()}));}
 let mut candidates=vec![];let mut receipts=vec![];
 for(path,mut rows)in edits{check(c)?;let source=map[path];rows.sort_by_key(|e|e.start);if rows.windows(2).any(|p|p[0].end>p[1].start){return Err("E_SCOPE: compiler source adaptations overlap".into());}
  let mut result=source.to_owned();for e in rows.iter().rev(){result.replace_range(e.start..e.end,&e.replacement);}
  for e in rows{receipts.push(json!({"path":path,"sourceSpan":[e.start,e.end],"beforeSha256":sha(&source[e.start..e.end]),"replacement":e.replacement,"derivation":e.evidence}));}
  candidates.push(json!({"path":path,"beforeSha256":sha(source),"source":result,"sha256":sha(&result)}));
 }
 let pin=digest("control.compiler-feedback.source-repair",&json!({"snapshot":snapshot,"observation":observation,"dependencySignatures":q["dependencySignatures"]}))?;
 Ok(json!({"schema":"asterion.control.compiler-feedback-source-candidate/1","state":if candidates.is_empty(){"compiler-feedback-unresolved"}else{"compiler-guided-source-candidate"},"complete":true,"objectiveComplete":false,"inputDigest":pin,"candidateFiles":candidates,"sourceAdaptations":receipts,"unresolvedDiagnostics":unresolved,"originalCompilerDiagnostics":expected_count,"candidateCompilerReexecutionObserved":false,"independentBehaviorEstablished":false,"originalSnapshotModified":false,"publicationAuthorized":false,"externalEffectsAuthorized":false,"generalEngineeringQualified":false}))
}
#[cfg(test)]
mod tests{
 use super::*;
 #[test]fn feedback_adapter_derives_iterator_from_original_typed_signature_and_rejects_ambiguous_alternatives(){
  let source="class Audit { void run(Roster r){ for(final String member:r.memberSet()){if(member.isEmpty())continue; use(member);} } }";
  let raw="Audit.java:1: error: cannot find symbol\n  symbol: method memberSet()\n  location: variable r of type Roster\n1 error";
  let signature="public class api.Roster {\n public java.util.Iterator<java.lang.String> members();\n public java.util.Iterator<java.lang.String> warnings();\n}";
  let q=json!({"snapshot":{"files":[{"path":"Audit.java","source":source,"sha256":sha(source)}]},"compilerObservation":{"compiler":"javac","exitCode":1,"diagnosticText":raw,"diagnosticSha256":sha(raw),"sourcePins":{"Audit.java":sha(source)}},"dependencySignatures":[{"class":"api.Roster","javap":signature,"signatureSha256":sha(signature),"artifactSha256":"a".repeat(64)}]});
  let result=propose(&q,&AtomicBool::new(false)).unwrap();assert_eq!(result["state"],"compiler-guided-source-candidate");
  let next=result["candidateFiles"][0]["source"].as_str().unwrap();assert!(next.contains("r.members()")&&next.contains("final String member = __controlIterator0.next()")&&next.contains("if(member.isEmpty())continue; use(member);"));assert_eq!(result["candidateCompilerReexecutionObserved"],false);assert_eq!(result["publicationAuthorized"],false);
  let mut changed=q.clone();changed["compilerObservation"]["sourcePins"]["Audit.java"]=json!("0".repeat(64));assert!(propose(&changed,&AtomicBool::new(false)).is_err());
  let mut ambiguous=q.clone();let extra="public class api.Roster {\n public java.util.Iterator<java.lang.String> members();\n public java.util.Iterator<java.lang.String> member();\n}";ambiguous["dependencySignatures"][0]["javap"]=json!(extra);ambiguous["dependencySignatures"][0]["signatureSha256"]=json!(sha(extra));
  assert_eq!(propose(&ambiguous,&AtomicBool::new(false)).unwrap()["state"],"compiler-feedback-unresolved");
 }
}
